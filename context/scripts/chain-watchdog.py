"""The chain's watchdog: keeps opencode working on the chain's orders with free models.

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
Claude Code still reviews, merges and opens the next orders.

    pythonw context/scripts/chain-watchdog.py      (detached, Windows)
"""

import base64
import json
import os
import re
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

# Free models only (the maintainer's rule); the order of OPENCODE-CHAIN.md.
TIERS = {
    1: [
        "opencode/big-pickle",
        "opencode/hy4-flash-free",
        "opencode/deepseek-v4.1-flash-free",
        "openrouter/google/gemma-4-31b-it:free",
    ],
    2: [
        "nvidia/moonshotai/kimi-k3.1-pro",
        "nvidia/mistralai/mistral-large-4-1t-a52b",
        "opencode/nemotron-3.5-super-vl-free",
        "openrouter/nvidia/nemotron-3-ultra-550b-a55b:free",
        "opencode/big-pickle",
    ],
}


def say(msg):
    line = time.strftime("%Y-%m-%d %H:%M:%S ") + msg
    with OUT.open("a", encoding="utf-8") as f:
        f.write(line + "\n")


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
    out = subprocess.run(["netstat", "-ano"], capture_output=True, text=True).stdout
    for line in out.splitlines():
        if ":4096 " in line and "LISTENING" in line:
            pid = line.split()[-1]
            subprocess.run(["taskkill", "/PID", pid, "/F"], capture_output=True)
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


def first_open_order():
    for line in ORDERS.read_text(encoding="utf-8").splitlines():
        m = re.match(r"\|\s*(\d{3})\s*\|\s*open\s*\|(.*)\|", line)
        if m:
            tier = 2 if re.search(r"\btier 2\b", m.group(2)) else 1
            return m.group(1), tier
    return None, None


def reported(num):
    return f"## ORDER {num}" in (LOG.read_text(encoding="utf-8") if LOG.exists() else "")


def last_message(sid):
    msgs = api("GET", f"/api/session/{sid}/message?limit=1") or []
    return msgs[0] if msgs else {}


def busy(sid):
    t = api("GET", f"/api/session/{sid}")["time"]
    return t.get("busy", 0) > t.get("idle", 0)


def kickoff(num):
    return (
        f"Read context/prompts/OPENCODE-CHAIN.md and carry out ONE order of the chain: "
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
        ["git", "-C", str(WORKTREE), "rev-parse", "HEAD"], capture_output=True, text=True
    ).stdout.strip()
    dirty = subprocess.run(
        ["git", "-C", str(WORKTREE), "status", "--porcelain"], capture_output=True, text=True
    ).stdout
    return f"{head}:{hash(dirty)}:{LOG.stat().st_size if LOG.exists() else 0}"


def tick(st):
    if not listening():
        start_server()
    num, tier = first_open_order()
    if num is None or reported(num):
        return
    o = st.setdefault("orders", {}).setdefault(num, {"model": 0, "nudges": 0, "seen": ""})
    models = TIERS[tier]
    if o["model"] >= len(models):
        if not ALERT.exists():
            ALERT.write_text(f"# Order {num}: every free model of tier {tier} failed or stalled.\n")
            say(f"ALERT order {num}")
        return
    model = models[o["model"]]
    sid = o.get("session")
    if sid is None:
        if set_model(model):
            stop_server()
            start_server()
        sid = api("POST", "/api/session", {"title": f"Chain order {num}"})["id"]
        o["session"] = sid
        api("POST", f"/api/session/{sid}/prompt", {"text": kickoff(num)})
        say(f"order {num}: session {sid} on {model}")
        return
    if busy(sid):
        return
    last = last_message(sid)
    err = (last.get("error") or {}).get("type", "")
    fp = fingerprint(num)
    if err.startswith("provider") or o["nudges"] >= MAX_NUDGES:
        why = err or "stalled"
        o["model"] += 1
        o["nudges"] = 0
        say(f"order {num}: {model} {why}; next model")
        if o["model"] < len(models):
            set_model(models[o["model"]])
            stop_server()
            start_server()
            api("POST", f"/api/session/{sid}/prompt", {"text": nudge(num)})
        return
    if fp == o["seen"]:
        o["nudges"] += 1
    else:
        o["nudges"] = 0
    o["seen"] = fp
    api("POST", f"/api/session/{sid}/prompt", {"text": nudge(num)})
    say(f"order {num}: nudged ({o['nudges']}) on {model}")


def main():
    st = json.loads(STATE.read_text(encoding="utf-8")) if STATE.exists() else {}
    say("watchdog up")
    while True:
        try:
            tick(st)
        except Exception as e:  # keep watching; the log says what failed
            say(f"error: {e!r}")
        STATE.write_text(json.dumps(st, indent=2), encoding="utf-8")
        time.sleep(EVERY_S)


if __name__ == "__main__":
    main()
