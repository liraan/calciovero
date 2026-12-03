"""The chain's watchdog (session titles in Italian: the maintainer reads them in the opencode app): keeps opencode working on the chain's orders with free models.

Runs on its own (no Claude Code tokens). Every few minutes it:
  - starts the opencode server if it is not listening (port 4096, the permanent
    password in ~/.config/opencode/secrets/server-password);
  - finds the first `open` order in target/opencode-orders.md;
  - gives each order its own session, on the first model of the order's tier
    ("tier 2" in the order's text, else tier 1), so the context stays small;
  - when the session is idle without having reported the order: nudges it to go on;
  - when the provider fails (401, 429, quota...): moves to the next free model;
  - after too many nudges with nothing new: moves up a model; when none is
    left, writes target/chain-ALERT.md and waits for Claude Code.
When no order is open it wakes the coordinator (context/prompts/OPENCODE-COORDINATOR.md,
tier 2), which reviews, merges when Claude Code is away, and opens the next orders.

    pythonw context/scripts/chain-watchdog.py      (detached, Windows)
"""

import base64
import json
import os
import re
import shutil
import socket
import subprocess
import time
import urllib.request
from pathlib import Path

HOME = Path.home()
REPO = HOME / "calciovero"
WORKTREE = HOME / "calciovero-oc"
TARGET = REPO / "target"
ORDERS = TARGET / "opencode-orders.md"
LOG = TARGET / "opencode-log.md"
STATE = TARGET / "chain-watchdog.json"
OUT = TARGET / "chain-watchdog.log"
ALERT = TARGET / "chain-ALERT.md"
CLI = HOME / "AppData/Roaming/ai.opencode.desktop/cli/2.4.3-x64/opencode-cli.exe"
CONFIG = HOME / ".config/opencode/opencode.json"
PASSWORD = (HOME / ".config/opencode/secrets/server-password").read_text().strip()
BASE = "http://127.0.0.1:4096"
EVERY_S = 300
MAX_NUDGES = 4
# When this watchdog started the server (epoch ms; 0 = it found one running).
# A session whose last "busy" mark is older cannot be working: the server that
# ran it died before writing "idle" (a reboot), and it would wait forever.
SERVER_SINCE_MS = 0

# Free models only (the maintainer's rule); the order of OPENCODE-CHAIN.md.
TIERS = {
    1: [
        "opencode/big-pickle",
        "opencode/hy4-flash-free",
        "opencode/deepseek-v4.1-flash-free",
        "openrouter/google/gemma-4-31b-it:free",
        # The local FreeLLMAPI pool (C:/Users/liraan/tools/freellmapi, started
        # by start-chain.ps1): free providers behind one endpoint, last resort.
        "freellmapi/auto:smart",
    ],
    # The collaudo's tier: a model that does not exist first, to prove the
    # move to the next model on a provider error.
    "test": [
        "opencode/no-such-model-for-the-collaudo",
        "opencode/big-pickle",
    ],
    "design": [
        "nvidia/moonshotai/kimi-k3.1-pro",
        "nvidia/mistralai/mistral-large-4-1t-a52b",
        "nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b",
        "opencode/mimo-v2.6-flash-free",
    ],
    2: [
        "nvidia/moonshotai/kimi-k3.1-pro",
        "nvidia/mistralai/mistral-large-4-1t-a52b",
        "opencode/nemotron-3.5-super-vl-free",
        "openrouter/nvidia/nemotron-3-ultra-550b-a55b:free",
        "opencode/big-pickle",
        "freellmapi/auto:smart",
    ],
}


def say(msg):
    line = time.strftime("%Y-%m-%d %H:%M:%S ") + msg
    with OUT.open("a", encoding="utf-8") as f:
        f.write(line + "\n")


NTFY_TOPIC_FILE = HOME / ".config/opencode/secrets/ntfy-topic"
NTFY_REPORTS_FILE = HOME / ".config/opencode/secrets/ntfy-topic-reports"
SUMMARY_EVERY_S = 3 * 3600
OPENCODE_WEB = "opencode://"  # the opencode app (the web view's login breaks on the phone)
NTFY_CLAUDE_FILE = HOME / ".config/opencode/secrets/ntfy-topic-claude"
CLAUDE_INBOX = TARGET / "claude-inbox.md"
CLAUDE_RUN_LOG = TARGET / "claude-headless.log"
CLAUDE_INTERACTIVE = TARGET / "claude-interactive"  # touched by a session with a window
CLAUDE_HEARTBEAT_S = 2 * 3600  # a run at most every two hours with nothing new
CLAUDE_REST_S = 6 * 3600  # after a failed run (the weekly credit, most likely)
COOLDOWN_S = 3 * 3600  # how long the free quotas are given to come back
DAY_HOURS = range(8, 23)  # no periodic summary at night


NTFY_COORD_FILE = HOME / ".config/opencode/secrets/ntfy-topic-coord"


def notify_coord(line):
    """Every message on the coordination line, both ways, to its own channel."""
    if NTFY_COORD_FILE.exists():
        notify(line, priority=3, topic_file=NTFY_COORD_FILE)


def buttons(topic_file, topic):
    """Each channel's own buttons (ntfy actions: a tap publishes the word to the
    channel itself, as if the maintainer had written it) and its footer."""
    url = "https://ntfy.sh/" + topic
    def b(label, word):
        return f"http, {label}, {url}, method=POST, body={word}, clear=true"
    if topic_file == NTFY_COORD_FILE:
        pause = b("Riprendi", "riprendi") if PAUSED.exists() else b("Pausa", "pausa")
        return ([b("Stato", "stato"), pause, b("Ancora", "ancora")],
                "Comandi: stato, pausa, riprendi, subentra, ancora, prossimo, comandi")
    if topic_file == NTFY_REPORTS_FILE:
        return [b("Stato", "stato")], "Scrivi qualsiasi cosa qui per lo stato"
    return [], ""


def notify(line, priority=4, topic_file=None, actions=None, footer=None):
    """A short generic notice to the maintainer's phone (ntfy). Only the line
    leaves the PC: the content is read in the opencode app."""
    # The questions channel carries only the doctrine questions; everything
    # else goes to the coordination channel (the maintainer, 2026-12-02).
    topic_file = topic_file or (NTFY_COORD_FILE if NTFY_COORD_FILE.exists() else NTFY_TOPIC_FILE)
    if not topic_file.exists():
        return
    topic = topic_file.read_text().strip()
    own, foot = buttons(topic_file, topic)
    actions = own if actions is None else actions
    foot = foot if footer is None else footer
    body = line + ("\n\n" + foot if foot else "")
    try:
        req = urllib.request.Request(
            "https://ntfy.sh/" + topic, data=body.encode("utf-8"), method="POST")
        req.add_header("Title", "Calcio Vero")
        req.add_header("Priority", str(priority))
        req.add_header("Tags", "cv-out")
        if actions:
            req.add_header("Actions", "; ".join(actions[:3]))
        # A tap opens the opencode app.
        req.add_header("Click", OPENCODE_WEB)
        urllib.request.urlopen(req, timeout=15).read()
        say("notified: " + line)
    except Exception as e:
        say(f"notify failed: {e!r}")


def api(method, path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(BASE + path, data=data, method=method)
    token = base64.b64encode(f"opencode:{PASSWORD}".encode()).decode()
    req.add_header("Authorization", "Basic " + token)
    if data is not None:
        req.add_header("Content-Type", "application/json")
    with urllib.request.urlopen(req, timeout=30) as r:
        raw = r.read()
    return json.loads(raw)["data"] if raw else None


def listening():
    with socket.socket() as s:
        s.settimeout(2)
        return s.connect_ex(("127.0.0.1", 4096)) == 0


def start_server():
    global SERVER_SINCE_MS
    SERVER_SINCE_MS = int(time.time() * 1000)
    env = dict(os.environ, OPENCODE_SERVER_PASSWORD=PASSWORD)
    log = (TARGET / "opencode-serve.log").open("a", encoding="utf-8")
    subprocess.Popen(
        [str(CLI), "serve", "--port", "4096", "--hostname", "0.0.0.0"],
        cwd=WORKTREE, env=env, stdout=log, stderr=log,
        creationflags=getattr(subprocess, "DETACHED_PROCESS", 0)
        | getattr(subprocess, "CREATE_NEW_PROCESS_GROUP", 0),
    )
    for _ in range(30):
        if listening():
            say("server started")
            return
        time.sleep(2)
    say("server did not start")


def stop_server():
    # Started from the desktop icon the watchdog has no console: give the
    # children none either, and read their output whatever its code page.
    quiet = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    out = subprocess.run(["netstat", "-ano"], capture_output=True, stdin=subprocess.DEVNULL,
                         creationflags=quiet).stdout or b""
    for line in out.decode("utf-8", errors="replace").splitlines():
        if ":4096 " in line and "LISTENING" in line:
            pid = line.split()[-1]
            subprocess.run(["taskkill", "/PID", pid, "/F"], capture_output=True,
                           stdin=subprocess.DEVNULL, creationflags=quiet)
            say(f"server stopped (pid {pid})")
    time.sleep(3)


def set_model(model):
    cfg = json.loads(CONFIG.read_text(encoding="utf-8"))
    if cfg.get("model") == model:
        return False
    cfg["model"] = model
    CONFIG.write_text(json.dumps(cfg, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    say(f"default model -> {model}")
    return True


# An order's number: 003, 003b, a fix order 003b-1, a test order T1.
ORDER_NUM = r"(\d{3}[a-z]?(?:-\d+)?|T\d+)"


def first_open_order():
    for line in ORDERS.read_text(encoding="utf-8").splitlines():
        m = re.match(r"\|\s*" + ORDER_NUM + r"\s*\|\s*open\s*\|(.*)\|", line)
        if m:
            text = m.group(2)
            tier = ("test" if re.search(r"\btier test\b", text)
                    else "design" if re.search(r"\btier design\b", text)
                    else 2 if re.search(r"\btier 2\b", text) else 1)
            return m.group(1), tier
    return None, None


def order_task(num):
    """The order's own words, short: what its executor session is doing."""
    for line in ORDERS.read_text(encoding="utf-8").splitlines():
        m = re.match(r"\|\s*" + re.escape(num) + r"\s*\|[^|]*\|(.*)\|", line)
        if m:
            bold = re.search(r"\*\*(.+?)\*\*", m.group(1))
            if bold and m.group(1).strip().startswith("**"):
                return bold.group(1).strip()  # the order's own title
            words = re.sub(r"^\s*the plan's Order \w+:\s*", "", m.group(1)).split(" — ")[0]
            words = re.sub(r"^\s*tier \w+[.,:]?\s*", "", words)
            # Its first sentence or clause, cut between two words, never mid-word.
            words = re.split(r"(?<=[a-z0-9)])[.:;]\s| \(|, on branch", words.strip())[0].strip()
            if len(words) > 60:
                words = words[:60].rsplit(" ", 1)[0].rstrip(",;:") + "…"
            return words
    return ""


def reported(num):
    # Exact number: the report of 003b is not the report of 003b-1, nor 003's.
    log = LOG.read_text(encoding="utf-8") if LOG.exists() else ""
    return re.search(r"(?m)^## ORDER " + re.escape(num) + r"(?![\w-])", log) is not None


def last_message(sid):
    msgs = api("GET", f"/api/session/{sid}/message?limit=1") or []
    return msgs[0] if msgs else {}


def busy(sid):
    t = api("GET", f"/api/session/{sid}")["time"]
    mark = t.get("busy", 0)
    return mark > t.get("idle", 0) and mark > SERVER_SINCE_MS


def kickoff(num):
    design = "tier design" in ORDERS.read_text(encoding="utf-8").split(f"| {num} |")[-1].split("\n")[0]
    return (
        ("This is an interface order: follow also context/prompts/OPENCODE-DESIGN.md "
         "(capture the screen, look at it, correct, at most five rounds). " if design else "")
        + f"Read context/prompts/OPENCODE-CHAIN.md and carry out ONE order of the chain: "
        f"order {num} in C:/Users/liraan/calciovero/target/opencode-orders.md, on the branch "
        f"oc/{num} in the worktree C:/Users/liraan/calciovero-oc, based on origin/main. "
        "Run every long job in the FOREGROUND (CARGO_BUILD_JOBS=1, "
        "CARGO_TARGET_DIR=C:/Users/liraan/calciovero-oc/target-oc); never wait for a background job. "
        "When done, write the report at the end of target/opencode-log.md, set the order to "
        "reported, and stop."
    )


def nudge(num):
    return (
        f"Continue order {num} from where you stopped: look at the worktree and the branch "
        f"oc/{num}, finish what is missing, run long jobs in the foreground, then write the "
        "report and set the order to reported. If something blocks you, write it in the report "
        "under doubts and stop."
    )


def fingerprint(num):
    head = subprocess.run(
        ["git", "-C", str(WORKTREE), "rev-parse", "HEAD"], capture_output=True, text=True, stdin=subprocess.DEVNULL
    ).stdout.strip()
    dirty = subprocess.run(
        ["git", "-C", str(WORKTREE), "status", "--porcelain"], capture_output=True, text=True, stdin=subprocess.DEVNULL
    ).stdout
    return f"{head}:{hash(dirty)}:{LOG.stat().st_size if LOG.exists() else 0}"


def rows(status):
    out = []
    for line in ORDERS.read_text(encoding="utf-8").splitlines():
        m = re.match(r"\|\s*" + ORDER_NUM + r"\s*\|\s*" + status + r"\s*\|", line)
        if m:
            out.append(m.group(1))
    return out


def coordinator_kickoff():
    return (
        "You are the chain's coordinator. Read context/prompts/OPENCODE-COORDINATOR.md and "
        "do ONE round as it says (review the reported orders, merge only if Claude Code is "
        "away, open or write the next orders, write your report), then stop. Run long jobs in "
        "the FOREGROUND, one cargo job at a time."
    )


def coordinator_nudge():
    return (
        "Continue your coordinator round from where you stopped (context/prompts/"
        "OPENCODE-COORDINATOR.md); finish it, write the COORDINATOR report, then stop."
    )


def archive(sid):
    """Archived, never deleted (the maintainer): the app hides it, its archive keeps it."""
    try:
        api("PATCH", f"/api/session/{sid}", {"time": {"archived": int(time.time() * 1000)}})
        say(f"session {sid} archived")
    except Exception as e:
        say(f"archive failed: {e!r}")


def archive_finished(st):
    """The executor sessions of orders no longer open, and the ones a new
    model replaced, go to the archive, so the app shows only the live ones."""
    open_now = set(rows("open"))
    for num, o in st.get("jobs", {}).items():
        for old in o.get("old_sessions", []):
            if old not in o.get("archived", []):
                archive(old)
                o.setdefault("archived", []).append(old)
        sid = o.get("session")
        if num != "coord" and sid and num not in open_now and sid not in o.get("archived", []):
            archive(sid)
            o.setdefault("archived", []).append(sid)


def drive(st, key, models, kickoff_text, nudge_text, title):
    """One session per job; nudge when idle; next free model on an error or a stall."""
    o = st.setdefault("jobs", {}).setdefault(key, {"model": 0, "nudges": 0, "seen": ""})
    if o["model"] >= len(models):
        # Every free model of the tier failed: the free quotas come back by
        # themselves, so wait and start the list again (the maintainer's rule:
        # free models only, never a paid one).
        if not o.get("exhausted_at"):
            o["exhausted_at"] = time.time()
            ALERT.write_text(f"# {title}: every free model failed or stalled; retrying in "
                             f"{COOLDOWN_S // 3600} hours.\n")
            say(f"ALERT {title}")
            notify(f"Modelli gratuiti esauriti per: {title}. Riprovo da solo tra "
                   f"{COOLDOWN_S // 3600} ore, non devi fare niente.")
        elif time.time() - o["exhausted_at"] >= COOLDOWN_S:
            o["model"] = 0
            o["nudges"] = 0
            o.pop("exhausted_at", None)
            o["resume"] = True
            ALERT.unlink(missing_ok=True)
            say(f"{title}: cooldown over, the free models again")
            notify(f"Riprovo con i modelli gratuiti: {title}")
        return
    model = models[o["model"]]
    sid = o.get("session")
    if sid is None:
        if set_model(model):
            stop_server()
            start_server()
        sid = api("POST", "/api/session", {"title": title})["id"]
        o["session"] = sid
        first = kickoff_text + ("\n\n" + nudge_text if o.pop("resume", False) else "")
        api("POST", f"/api/session/{sid}/prompt", {"text": first})
        say(f"{title}: session {sid} on {model}")
        what = f" - ordine {key}: {order_task(key)}" if key != "coord" else ""
        notify(f"Al lavoro: {title}{what}", priority=3)
        return
    if busy(sid):
        return
    last = last_message(sid)
    err = ((last.get("error") or (last.get("retry") or {}).get("error") or {})
           .get("type", ""))
    if err.startswith("provider") or o["nudges"] >= MAX_NUDGES:
        # A session keeps the model it was opened with: the next model needs a
        # new session, which picks the work up from the worktree and the branch.
        o["model"] += 1
        o["nudges"] = 0
        say(f"{title}: {model} {err or 'stalled'}; next model in a new session")
        try:
            api("POST", f"/api/session/{sid}/abort", {})
        except Exception:
            pass  # an older server has no abort: the old session just stays idle
        o["old_sessions"] = o.get("old_sessions", []) + [sid]
        o["session"] = None
        o["resume"] = True
        return
    fp = fingerprint(key)
    o["nudges"] = o["nudges"] + 1 if fp == o["seen"] else 0
    o["seen"] = fp
    api("POST", f"/api/session/{sid}/prompt", {"text": nudge_text})
    say(f"{title}: nudged ({o['nudges']}) on {model}")


def relay(st):
    """Posts every new section of the log, and the alert, to the session
    "Chain reports", so the maintainer reads them in the opencode app on his
    phone. The server has no message without a reply: the model answers one word."""
    text = LOG.read_text(encoding="utf-8") if LOG.exists() else ""
    sent = st.get("relayed", len(text))
    news = text[sent:]
    if ALERT.exists() and not st.get("alert_relayed"):
        news += "\n" + ALERT.read_text(encoding="utf-8")
        st["alert_relayed"] = True
    if not ALERT.exists():
        st["alert_relayed"] = False
    st["relayed"] = len(text)
    if not news.strip():
        return
    sid = st.get("reports_session")
    if sid is None:
        sid = api("POST", "/api/session", {"title": "Catena - rapporti"})["id"]
        st["reports_session"] = sid
    api("POST", f"/api/session/{sid}/prompt", {"text": (
        "A new report of the chain, for the maintainer to read on his phone. Do not act on it and use "
        "no tool. Reply in Italian, plain and short (at most ten lines): what was done, whether it "
        "went well, the key numbers, and any question or doubt for him.\n\n" + news.strip())})
    say("relayed a report")


def to_reports(line, priority=3):
    if NTFY_REPORTS_FILE.exists():
        notify(line, priority=priority, topic_file=NTFY_REPORTS_FILE)


def text_of(m):
    if m.get("text"):
        return m["text"]
    return "".join(c.get("text") or "" for c in (m.get("content") or [])
                   if c.get("type") == "text")


def forward_summaries(st):
    """The model's Italian summaries of the reports, from the session
    "Catena - rapporti" to the reports channel on the phone."""
    sid = st.get("reports_session")
    if sid is None:
        return
    done = set(st.get("summaries_sent", []))
    msgs = api("GET", f"/api/session/{sid}/message?limit=10") or []
    if not done:  # the first time: only what comes from now on
        st["summaries_sent"] = [m["id"] for m in msgs]
        return
    for m in reversed(msgs):
        if m.get("type") != "assistant" or m["id"] in done or not m.get("time", {}).get("completed"):
            continue
        body = text_of(m).strip()
        done.add(m["id"])
        if body:
            to_reports(body[:3500])
    st["summaries_sent"] = sorted(done)[-200:]


def roadmap_phase():
    road = TARGET.parent / "context" / "plans" / "ROADMAP.md"
    if not road.exists():
        return "-"
    for line in road.read_text(encoding="utf-8").splitlines():
        if line.startswith("## Phase") and "we are here" in line:
            return line[3:].split("←")[0].strip().replace("Phase", "Fase").split(" (")[0]
    return "-"


def periodic_summary(st):
    """A summary at every merged order, and every three hours by day."""
    merged = len(rows("merged"))
    now = time.time()
    closed = merged > st.get("merged_seen", merged)
    st["merged_seen"] = merged
    due = (now - st.get("summary_at", 0) >= SUMMARY_EVERY_S
           and time.localtime(now).tm_hour in DAY_HOURS)
    if closed or due:
        st["summary_at"] = now
        to_reports(("Ordine chiuso.\n" if closed else "Riepilogo.\n") + status_line(st), 3)


QUESTIONS = TARGET / "chain-questions.md"
ANSWERS = TARGET / "chain-answers.md"
MARK = "[watchdog] "


def ask(st):
    """Doctrine questions to the maintainer's phone and his answers back.

    The coordinator writes each question in target/chain-questions.md as a
    block starting `## Q-<n>` with lettered options; each new block is posted
    to the session "Chain questions". What the maintainer types in that
    session (e.g. "Q-3 B") is appended to target/chain-answers.md, which the
    coordinator reads."""
    text = QUESTIONS.read_text(encoding="utf-8") if QUESTIONS.exists() else ""
    sid = st.get("dialogue_session")
    blocks = re.split(r"(?m)^(?=## Q-)", text)
    asked = set(st.get("asked", []))
    new = [b.strip() for b in blocks if b.startswith("## Q-") and b.split()[1] not in asked]
    if new:
        if sid is None:
            return  # the line is opened by dialogue() first
        for b in new:
            api("POST", f"/api/session/{sid}/prompt", {"text": MARK + (
                "A doctrine question for the maintainer. Do not act on it and use no tool: "
                "reply only: waiting for the maintainer's answer (e.g. 'Q-1 B').\n\n" + b)})
            asked.add(b.split()[1])
            say(f"asked {b.split()[1]}")
            q = b.split()[1]
            letters = re.findall(r"(?m)^\s*(?:[-*]\s*)?\**([A-C])\)", b)
            url = "https://ntfy.sh/" + NTFY_TOPIC_FILE.read_text().strip()
            acts = [f"http, {l}, {url}, method=POST, body={q} {l}, clear=true"
                    for l in dict.fromkeys(letters)]
            notify(b.replace("## ", "", 1)[:3000], priority=4, topic_file=NTFY_TOPIC_FILE,
                   actions=acts, footer=f"Rispondi con un pulsante o scrivi: {q} A/B/C")
        st["asked"] = sorted(asked)
    if sid is None:
        return
    seen = set(st.get("answered_msgs", []))
    for m in api("GET", f"/api/session/{sid}/message?limit=50") or []:
        if m.get("type") != "user" or m["id"] in seen:
            continue
        body = ((m.get("text") or (m.get("payload") or {}).get("text")) or "").strip()
        if not re.match(r"(\[Claude Code\] )?Q-\d+", body):
            continue  # not an answer: dialogue() takes it
        seen.add(m["id"])
        notify_coord(f"Risposta a una domanda: {body.split()[0] if not body.startswith('[') else body.split()[2]}")
        with ANSWERS.open("a", encoding="utf-8") as f:
            f.write(time.strftime("%Y-%m-%d %H:%M ") + body.strip().splitlines()[0][:500] + "\n")
        say("answer recorded")
    st["answered_msgs"] = sorted(seen)


DESIGN_REQUESTS = TARGET / "design-requests.md"


def collect_design(st):
    """What the maintainer writes in the design session goes to
    target/design-requests.md; the coordinator makes orders of it."""
    sid = st.get("design_session")
    if sid is None:
        sid = api("POST", "/api/session", {
            "title": "Catena - design (scrivi qui cosa vuoi nell'interfaccia)"})["id"]
        st["design_session"] = sid
        api("POST", f"/api/session/{sid}/prompt", {"text": MARK + (
            "This session collects the maintainer's wishes for the game's interface. Use no "
            "tool and do not act. Reply in Italian, one line: 'Scrivi qui cosa vuoi cambiare "
            "nell'interfaccia: il coordinatore ne fa un ordine di design.'")})
        return
    seen = set(st.get("design_msgs", []))
    for m in api("GET", f"/api/session/{sid}/message?limit=50") or []:
        if m.get("type") != "user" or m["id"] in seen:
            continue
        seen.add(m["id"])
        body = (m.get("text") or (m.get("payload") or {}).get("text")) or ""
        if body.startswith(MARK) or not body.strip():
            continue
        with DESIGN_REQUESTS.open("a", encoding="utf-8") as f:
            f.write("## " + time.strftime("%Y-%m-%d %H:%M") + "\n" + body.strip() + "\n\n")
        say("design request recorded")
    st["design_msgs"] = sorted(seen)


OUTBOX = TARGET / "coordinator-outbox.md"
INBOX = TARGET / "coordinator-inbox.md"
PRESENT = TARGET / "claude-present"
CLAUDE = "[Claude Code] "


def claude_present():
    return PRESENT.exists() and time.time() - PRESENT.stat().st_mtime < 3 * 3600


def dialogue(st):
    """The coordinator's line to Claude Code, or to the maintainer when Claude Code
    is away. The coordinator writes `## M-<n>` blocks in target/coordinator-outbox.md;
    each is posted to the session "Catena - coordinatore <-> Claude / te", addressed
    to whoever is there. Replies typed in that session (Claude Code's start with
    "[Claude Code] ") go to target/coordinator-inbox.md, which the coordinator reads."""
    sid = st.get("dialogue_session")
    if sid is None:
        sid = api("POST", "/api/session", {"title": "Catena - coordinatore <-> Claude / te (domande: rispondi Q-n A/B/C)"})["id"]
        st["dialogue_session"] = sid
    text = OUTBOX.read_text(encoding="utf-8") if OUTBOX.exists() else ""
    sent = set(st.get("outbox_sent", []))
    for b in re.split(r"(?m)^(?=## M-)", text):
        if not b.startswith("## M-") or b.split()[1] in sent:
            continue
        to = "Claude Code" if claude_present() else "il maintainer (Claude Code e' assente)"
        api("POST", f"/api/session/{sid}/prompt", {"text": MARK + (
            f"A message of the chain's coordinator, for {to}. Use no tool and do not act. "
            "Reply in Italian, one line: who it is for and that the reply goes here.\n\n" + b.strip())})
        sent.add(b.split()[1])
        say(f"coordinator message {b.split()[1]} -> {to}")
        if claude_present():
            notify(f"Il coordinatore scrive a Claude ({b.split()[1]})", priority=3)
        else:
            notify(f"Il coordinatore ti scrive ({b.split()[1]}): apri 'Catena - coordinatore <-> Claude / te'")
    st["outbox_sent"] = sorted(sent)
    seen = set(st.get("inbox_msgs", []))
    for m in api("GET", f"/api/session/{sid}/message?limit=50") or []:
        if m.get("type") != "user" or m["id"] in seen:
            continue
        seen.add(m["id"])
        body = ((m.get("text") or (m.get("payload") or {}).get("text")) or "").strip()
        if body.startswith(MARK) or not body or re.match(r"(\[Claude Code\] )?Q-\d+", body):
            continue
        who = "Claude Code" if body.startswith(CLAUDE) else "maintainer"
        with INBOX.open("a", encoding="utf-8") as f:
            f.write(f"## {time.strftime('%Y-%m-%d %H:%M')} · from {who}\n{body.removeprefix(CLAUDE)}\n\n")
        say(f"reply from {who} recorded")
        notify_coord(f"{'Claude' if who == 'Claude Code' else 'Tu'} -> coordinatore")
    st["inbox_msgs"] = sorted(seen)


PAUSED = TARGET / "chain-paused"


def status_line(st=None):
    """The chain in a few lines, for the phone."""
    num, _ = first_open_order()
    held = len(rows("held")) + max(0, len(rows("open")) - 1)
    who = "Claude Code" if claude_present() else "il coordinatore"
    last = OUT.read_text(encoding="utf-8").strip().splitlines()[-1] if OUT.exists() else "-"
    return "\n".join([
        "In pausa" if PAUSED.exists() else "Al lavoro",
        f"Ordine aperto: {num or 'nessuno'}" + (f" ({order_task(num)})" if num else ""),
        f"Ordini in attesa: {held}",
        f"Unisce su main: {who}",
        f"Server: {'acceso' if listening() else 'spento'}",
        f"Fase: {roadmap_phase()}",
        f"Modelli gratuiti rimasti nel livello: {models_left(st, num)}",
        f"Ultimo evento: {last[11:]}",
    ])


def models_left(st, num):
    if not st or num is None:
        return "-"
    _, tier = first_open_order()
    job = st.get("jobs", {}).get(num, {})
    return max(0, len(TIERS[tier]) - job.get("model", 0))


def command(word):
    """The maintainer's one-word commands from ntfy: stato, pausa, riprendi,
    subentra (the coordinator takes over now, as if Claude Code were away)."""
    if word == "stato":
        notify(status_line(STATE_NOW), priority=3)
    elif word == "pausa":
        PAUSED.touch()
        notify("Catena in pausa: i messaggi passano, nessun lavoro parte. Scrivi 'riprendi'.", 3)
    elif word == "riprendi":
        PAUSED.unlink(missing_ok=True)
        notify("Catena ripresa.", 3)
    elif word == "subentra":
        PRESENT.unlink(missing_ok=True)
        notify("Il coordinatore subentra adesso: unisce lui e scrive a te.", 3)
    elif word in ("ancora", "riprova"):
        # Try the free models again now, without waiting for the cooldown.
        n = 0
        for o in JOBS_NOW.values():
            if o.get("exhausted_at") or o.get("model", 0) > 0:
                o.update(model=0, nudges=0, resume=True)
                o.pop("exhausted_at", None)
                if o.get("session"):
                    o["old_sessions"] = o.get("old_sessions", []) + [o["session"]]
                    o["session"] = None
                n += 1
        ALERT.unlink(missing_ok=True)
        notify(f"Riprovo adesso dal primo modello gratuito ({n} lavori)." if n
               else "Nessun lavoro da riprovare: i modelli stanno andando.", 3)
    elif word in ("prossimo", "cambia"):
        # Move the open order to the next free model now.
        num, _ = first_open_order()
        o = JOBS_NOW.get(num) if num else None
        if o and o.get("session"):
            o["old_sessions"] = o.get("old_sessions", []) + [o["session"]]
            o.update(session=None, nudges=0, resume=True, model=o.get("model", 0) + 1)
            notify(f"Ordine {num}: passo al prossimo modello gratuito.", 3)
        else:
            notify("Nessun ordine al lavoro da spostare.", 3)
    elif word in ("comandi", "aiuto"):
        notify("Comandi: stato, pausa, riprendi, subentra, ancora (riprova i modelli gratuiti "
               "adesso), prossimo (l'ordine passa al modello successivo), comandi.", 3)
    else:
        return False
    say(f"command from ntfy: {word}")
    return True


STATE_NOW = {}
JOBS_NOW = {}  # the live jobs, so a command can change them


def ntfy_replies(st):
    STATE_NOW.clear()
    STATE_NOW.update(st)
    global JOBS_NOW
    JOBS_NOW = st.setdefault("jobs", {})
    """What the maintainer writes in either ntfy channel from his phone:
    "Q-n X" is an answer to a doctrine question, anything else a message to the
    coordinator. Our own notices carry the tag cv-out and are skipped."""
    for key, f in (("ntfy_since", NTFY_TOPIC_FILE), ("ntfy_coord_since", NTFY_COORD_FILE),
                   ("ntfy_reports_since", NTFY_REPORTS_FILE),
                   ("ntfy_claude_since", NTFY_CLAUDE_FILE)):
        if not f.exists():
            continue
        since = st.get(key, "10m")
        url = f"https://ntfy.sh/{f.read_text().strip()}/json?poll=1&since={since}"
        try:
            with urllib.request.urlopen(url, timeout=20) as r:
                lines = r.read().decode("utf-8").splitlines()
        except Exception as e:
            say(f"ntfy poll failed: {e!r}")
            continue
        for line in lines:
            m = json.loads(line)
            if m.get("event") != "message":
                continue
            st[key] = m["id"]
            if "cv-out" in (m.get("tags") or []):
                continue
            body = (m.get("message") or "").strip()
            if not body:
                continue
            stamp = time.strftime("%Y-%m-%d %H:%M")
            if f == NTFY_CLAUDE_FILE:  # a message to Claude Code
                if not CLAUDE_INBOX.exists():
                    CLAUDE_INBOX.write_text("# Messages to Claude Code\n\n<!-- read up to here -->\n",
                                            encoding="utf-8")
                with CLAUDE_INBOX.open("a", encoding="utf-8") as out:
                    out.write(f"\n## {stamp} · from the maintainer\n{body}\n")
                st["claude_wanted"] = True
                say("message for Claude Code recorded")
                continue
            if f == NTFY_REPORTS_FILE:  # anything written here asks for the state
                to_reports(status_line(st), 3)
                say("state asked from the reports channel")
                continue
            if command(body.lower()):
                continue
            if re.match(r"(?i)q-\d+", body):
                with ANSWERS.open("a", encoding="utf-8") as out:
                    out.write(f"{stamp} {body[:500]}\n")
                say("answer recorded from ntfy")
            else:
                with INBOX.open("a", encoding="utf-8") as out:
                    out.write(f"## {stamp} · from maintainer (ntfy)\n{body}\n\n")
                say("message recorded from ntfy")


def to_claude_channel(line, priority=3):
    if NTFY_CLAUDE_FILE.exists():
        notify(line, priority=priority, topic_file=NTFY_CLAUDE_FILE, actions=[],
               footer="Scrivi qui per parlare con Claude Code")


CLAUDE_PROC = {}


def remote_control_pids():
    out = subprocess.run(
        ["powershell", "-NoProfile", "-Command",
         "Get-CimInstance Win32_Process -Filter \"Name = 'claude.exe'\" | "
         "Where-Object { $_.CommandLine -match 'remote-control' } | "
         "ForEach-Object { $_.ProcessId }"],
        capture_output=True, text=True, stdin=subprocess.DEVNULL, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    return [p for p in out.stdout.split() if p.isdigit()]


def remote_control(st):
    """Remote Control on only while Claude Code has credit: off while the
    headless runs rest after a failure, on again when a run succeeds."""
    pids = remote_control_pids()
    resting = time.time() < st.get("claude_rest_until", 0)
    if resting and pids:
        for p in pids:
            subprocess.run(["taskkill", "/PID", p, "/T", "/F"], capture_output=True,
                           creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        say("Remote Control off: no credit")
        to_claude_channel("Remote Control spento: il credito di Claude Code e' esaurito. "
                          "Si riaccende da solo quando torna.", 4)
    elif not resting and not pids and not st.get("claude_failed_last"):
        subprocess.Popen(
            [shutil.which("claude") or str(HOME / ".local/bin/claude.exe"),
             "remote-control", "--name", "Calcio Vero"],
            cwd=str(TARGET.parent), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        say("Remote Control on")
        if st.get("rc_was_off"):
            to_claude_channel("Remote Control riacceso: Claude Code ha di nuovo credito.")
    st["rc_was_off"] = resting


def claude_headless(st):
    """Claude Code without a window (the maintainer, 2026-12-02): started when
    a report, a coordinator message or a maintainer's message to him arrives
    (or every two hours while an order is open), one run at a time, never
    while a session with a window is working. Permission mode auto, the
    maintainer's choice. Its last message goes to his Claude channel."""
    proc = CLAUDE_PROC.get("p")
    if proc is not None:
        if proc.poll() is None:
            return  # still running
        CLAUDE_PROC.pop("p")
        out = CLAUDE_RUN_LOG.read_text(encoding="utf-8", errors="replace") if CLAUDE_RUN_LOG.exists() else ""
        tail = out[st.get("claude_log_at", 0):].strip()
        st["claude_log_at"] = len(out)
        if proc.returncode == 0 and tail:
            st["claude_failed_last"] = False
            to_claude_channel(tail[-3500:])
            say("Claude Code run done")
        else:
            st["claude_failed_last"] = True
            st["claude_rest_until"] = time.time() + CLAUDE_REST_S
            say(f"Claude Code run failed ({proc.returncode})")
            to_claude_channel("Claude Code non e' disponibile (credito settimanale esaurito, probabilmente): "
                              "il coordinatore continua da solo. Riprovo tra 6 ore.", 4)
        return
    if time.time() < st.get("claude_rest_until", 0):
        return
    if CLAUDE_INTERACTIVE.exists() and time.time() - CLAUDE_INTERACTIVE.stat().st_mtime < 1800:
        return  # a session with a window is at work: it does the chain itself
    log = LOG.read_text(encoding="utf-8") if LOG.exists() else ""
    reports = len(re.findall(r"(?m)^## (ORDER|COORDINATOR)", log))
    outbox = TARGET / "coordinator-outbox.md"
    msgs = len(re.findall(r"(?m)^## M-", outbox.read_text(encoding="utf-8"))) if outbox.exists() else 0
    st.setdefault("claude_reports", reports)
    st.setdefault("claude_msgs", msgs)
    news = (st.get("claude_wanted") or reports > st["claude_reports"] or msgs > st["claude_msgs"])
    due = (time.time() - st.get("claude_at", 0) >= CLAUDE_HEARTBEAT_S
           and first_open_order()[0] is not None)
    if not (news or due):
        return
    st.update(claude_wanted=False, claude_reports=reports, claude_msgs=msgs, claude_at=time.time())
    with CLAUDE_RUN_LOG.open("a", encoding="utf-8") as out:
        out.write(f"\n\n=== run {time.strftime('%Y-%m-%d %H:%M')} ===\n")
    st["claude_log_at"] = len(CLAUDE_RUN_LOG.read_text(encoding="utf-8", errors="replace"))
    out = CLAUDE_RUN_LOG.open("a", encoding="utf-8")
    CLAUDE_PROC["p"] = subprocess.Popen(
        [shutil.which("claude") or str(HOME / ".local/bin/claude.exe"), "-p", "Read context/prompts/CLAUDE-HEADLESS.md and do what it says, now, to the end.",
         "--permission-mode", "auto", "--output-format", "text"],
        cwd=str(TARGET.parent), stdout=out, stderr=subprocess.STDOUT,
        # The SessionStart hook (.claude/settings.json) marks a session with a
        # window as present; this run has none, so it must not mark itself.
        env={**os.environ, "CALCIOVERO_HEADLESS": "1"},
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    say("Claude Code run started")
    to_claude_channel("Claude Code al lavoro.")


def tick(st):
    if not listening():
        start_server()
    ntfy_replies(st)
    archive_finished(st)
    claude_headless(st)
    remote_control(st)
    relay(st)
    forward_summaries(st)
    periodic_summary(st)
    ask(st)
    collect_design(st)
    dialogue(st)
    if PAUSED.exists():
        return  # the maintainer paused the chain: messages still flow, no work starts
    num, tier = first_open_order()
    if num is not None and not reported(num):
        title = "Catena - esecutore"  # one fixed name (the maintainer): the order is in its first message
        job = st.get("jobs", {}).get(num, {})
        if job.get("session") and job.get("title") != title:
            api("PATCH", f"/api/session/{job['session']}", {"title": title})
            job["title"] = title
        drive(st, num, TIERS[tier], kickoff(num), nudge(num), title)
        st["jobs"][num]["title"] = title
        return
    # No order to execute: the coordinator, when there is something to review,
    # or at most once an hour to open or write the next orders.
    pending = rows("reported")
    inbox = INBOX.stat().st_size if INBOX.exists() else 0
    if inbox != st.get("inbox_size", 0):
        st["inbox_size"] = inbox
        pending = pending + ["inbox"]
    size = DESIGN_REQUESTS.stat().st_size if DESIGN_REQUESTS.exists() else 0
    if size != st.get("design_size", 0):
        st["design_size"] = size
        pending = pending + ["design"]
    now = time.time()
    c = st.get("jobs", {}).get("coord")
    if not pending and now - st.get("coord_round", 0) < 3600:
        return
    if c and c.get("session") and not busy(c["session"]) and not pending and c.get("done"):
        st["jobs"].pop("coord")
        c = None
    if c is None:
        st["coord_round"] = now
    drive(st, "coord", TIERS[2], coordinator_kickoff(), coordinator_nudge(), "Catena - coordinatore")
    if not pending:
        st["jobs"]["coord"]["done"] = True


def main():
    st = json.loads(STATE.read_text(encoding="utf-8")) if STATE.exists() else {}
    if "orders" in st:  # the first state form
        st.setdefault("jobs", {}).update(st.pop("orders"))
    say("watchdog up")
    last_tick = 0.0
    while True:
        try:
            if time.time() - last_tick >= EVERY_S:
                last_tick = time.time()
                tick(st)
            else:
                # The phone is read every minute: answers and commands do not
                # wait for the work's five-minute round.
                ntfy_replies(st)
        except Exception as e:  # keep watching; the log says what failed
            say(f"error: {e!r}")
        STATE.write_text(json.dumps(st, indent=2), encoding="utf-8")
        time.sleep(60)


if __name__ == "__main__":
    main()
