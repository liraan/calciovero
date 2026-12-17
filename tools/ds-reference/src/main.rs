//! `ds-reference` — real football beside the engine.
//!
//! ```text
//! ds-reference wyscout --events events_Italy.json --matches matches_Italy.json \
//!     --label "Serie A 2017-18" --out L0-match/reference/serie-a-2017-18.json
//! ds-reference compare --reference L0-match/reference/serie-a-2017-18.json --seeds 42..71
//! ds-reference bundle --manifest L0-match/reference/bundle.json --out bundle.json
//! ds-reference scene --seeds 43..43
//! ds-reference sql --db archive.sqlite --save played-match.json --save another.json
//! ```

use std::collections::BTreeMap;
use std::fmt::Write;
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use ds_match::{MatchConfig, TraceSink};
use ds_model::Match;
use ds_reference::{Metric, Summary, bundle, engine, round3, sql, summarise, wyscout};

const HELP: &str = "\
ds-reference — real football beside the engine

USAGE:
    ds-reference wyscout --events <PATH> --matches <PATH> --label <TEXT> [--out <PATH>]
        Per-match averages of the public Wyscout soccer-logs (CC BY 4.0).
        Without --out, print the JSON.
    ds-reference compare --reference <PATH> [--seeds A..B] [--no-envelope]
        Play the engine on the seeds (default 42..71) and print both sides.
        The fixed 3x3 tactic envelope is measured unless --no-envelope is set;
        use it to measure a full season (380 seeds) at the Mid/Normal baseline.
    ds-reference bundle --manifest <PATH> [--out <PATH>]
        Flatten a bundle of real-match sources into one reference file.
        A team aggregate may be listed but cannot be truth for a metric.
        Without --out, print the JSON.
    ds-reference scene [--seeds A..B]
        Play the engine on the seeds (default 42..51) and print what the
        matches look like: teleports, the free ball, the keeper's mates in
        his area, the half the ball is in, the passes' direction, the
        forwards ahead of the ball, the ball behind its carrier.
    ds-reference sql --db <PATH> --save <PATH> [--save <PATH> ...]
        Build a SQLite archive from finished matches (MatchSave JSON): per
        match and per player counts, both rebuilt from the archived events
        and labelled with the ADR-116 source contract. The seed stays
        provenance. Refuses to overwrite an existing file.
    ds-reference trace --match <PATH> --out-trace <PATH> [--out-digest <PATH>] [--seeds A..B]
        Run the engine with trace enabled (ADR-123): writes JSONL trace of
        each carrier decision to --out-trace, and the final digest to
        --out-digest if given. Uses --seeds A..B (default 42..51).
    ds-reference validate-trace --trace <PATH>
        Check the invariants of a trace JSONL (ADR-123) and exit non-zero on
        the first violation: every launched action resolved exactly once, no
        orphan or duplicate resolution, no `error` outcome, and every option
        linked to an offered zone of the same target. The artifact of the
        funnel is checked with the tool that wrote it.
    ds-reference baseline-b --trace <PATH> [--trace <PATH> ...]
        Generate the Baseline B v1 descriptive report from one or more
        validated trace JSONL files.
    ds-reference --help
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ds-reference: {e}");
            ExitCode::FAILURE
        }
    }
}

fn value<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == key)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

fn values<'a>(args: &'a [String], key: &str) -> Vec<&'a str> {
    args.iter()
        .enumerate()
        .filter_map(|(i, a)| (a == key).then_some(args.get(i + 1)).flatten())
        .map(String::as_str)
        .collect()
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("wyscout") => run_wyscout(&args),
        Some("bundle") => run_bundle(&args),
        Some("compare") => run_compare(&args),
        Some("scene") => run_scene(&args),
        Some("sql") => run_sql(&args),
        Some("trace") => run_trace(&args),
        Some("validate-trace") => run_validate_trace(&args),
        Some("baseline-b") => run_baseline_b(&args),
        _ => {
            print!("{HELP}");
            Ok(())
        }
    }
}

fn run_sql(args: &[String]) -> Result<(), String> {
    let path = value(args, "--db").ok_or("--db is required")?;
    if Path::new(path).exists() {
        return Err(format!("{path}: exists; refusing to overwrite"));
    }
    let save_paths = values(args, "--save");
    if save_paths.is_empty() {
        return Err("--save is required (a finished MatchSave JSON)".into());
    }
    let mut saves = Vec::new();
    for save_path in save_paths {
        let bytes = std::fs::read(save_path).map_err(|e| format!("{save_path}: {e}"))?;
        let save =
            ds_match::MatchSave::from_bytes(&bytes).map_err(|e| format!("{save_path}: {e}"))?;
        saves.push((save, save_path.to_owned()));
    }
    let mut conn = rusqlite::Connection::open(path).map_err(|e| format!("{path}: {e}"))?;
    let written = sql::build(&mut conn, &saves)?;
    println!("{path}: {written} played matches archived");
    Ok(())
}

fn run_scene(args: &[String]) -> Result<(), String> {
    let (first, last) = parse_seeds(value(args, "--seeds").unwrap_or("42..51"))?;
    let mut all = Vec::new();
    for seed in first..=last {
        let m = ds_fixtures::match_fixture(seed)?;
        let pitch = (
            i32::from(m.pitch.length_m) * 100,
            i32::from(m.pitch.width_m) * 100,
        );
        let (result, record) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        all.push(ds_reference::scene::measure(
            &record,
            result.events.events(),
            pitch,
        ));
    }
    println!(
        "engine {} (seeds {first}..{last}, {} matches)",
        ds_match::SIM_VERSION,
        all.len()
    );
    print!(
        "{}",
        ds_reference::scene::report(&ds_reference::scene::sum(&all), all.len())
    );
    Ok(())
}

fn read<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let f = std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
    serde_json::from_reader(std::io::BufReader::new(f)).map_err(|e| format!("{path}: {e}"))
}

fn run_wyscout(args: &[String]) -> Result<(), String> {
    let events_path = value(args, "--events").ok_or("--events is required")?;
    let matches_path = value(args, "--matches").ok_or("--matches is required")?;
    let label = value(args, "--label").ok_or("--label is required")?;
    let events: Vec<wyscout::Event> = read(events_path)?;
    let matches: Vec<wyscout::Match> = read(matches_path)?;
    let summary = summarise(&wyscout::measure(&events, &matches));
    let json = reference_json(label, &summary);
    let text = serde_json::to_string_pretty(&json).map_err(|e| e.to_string())? + "\n";
    if let Some(out) = value(args, "--out") {
        return std::fs::write(out, text).map_err(|e| format!("{out}: {e}"));
    }
    print!("{text}");
    Ok(())
}

fn run_bundle(args: &[String]) -> Result<(), String> {
    let path = value(args, "--manifest").ok_or("--manifest is required")?;
    let manifest = bundle::read_manifest(path)?;
    let sources = bundle::load_sources(path, &manifest)?;
    let json = bundle::build(&manifest, &sources)?;
    let text = serde_json::to_string_pretty(&json).map_err(|e| e.to_string())? + "\n";
    if let Some(out) = value(args, "--out") {
        return std::fs::write(out, text).map_err(|e| format!("{out}: {e}"));
    }
    print!("{text}");
    Ok(())
}

fn reference_json(label: &str, s: &Summary) -> serde_json::Value {
    let metrics: serde_json::Map<String, serde_json::Value> = s
        .stats
        .iter()
        .map(|(m, st)| {
            let mut v = serde_json::json!({ "mean": st.mean, "sd": st.sd });
            if !m.note().is_empty() {
                v["note"] = serde_json::Value::from(m.note());
            }
            (m.key().to_owned(), v)
        })
        .collect();
    serde_json::json!({
        "label": label,
        "per": "match, both teams together",
        "matches": s.matches,
        "source": {
            "data": "Wyscout soccer-logs, Pappalardo, L. and Massucco, E. (2019), figshare, doi:10.6084/m9.figshare.c.4415000",
            "paper": "Pappalardo, L., Cintia, P., Rossi, A. et al. (2019), A public data set of spatio-temporal match events in soccer competitions, Scientific Data 6, 236, doi:10.1038/s41597-019-0247-7",
            "licence": "CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/)",
            "made_by": "tools/ds-reference (the raw data is not in the repository)"
        },
        "metrics": metrics
    })
}

/// A metric's verdict (DD-121 + DD-122). `covered` means the engine's
/// fixed-grid envelope meets the real interval union, with at least two
/// truth sources supporting the meeting when the bundle declares two or
/// more. `cop` stays the historical count of truth intervals containing
/// the printed Mid/Normal value; cross-check intervals are never counted.
///
/// Neither figure constrains a player or a squad: `uncovered` asks for an
/// investigation with partita vera and LUNA, not for a corrected number.
fn verdict(
    real: &serde_json::Value,
    mid: f64,
    env: engine::Envelope,
) -> (bool, usize, usize, usize) {
    let cov = bundle::coverage(real, mid);
    let (low, high) = match (
        real["range"]["low"].as_f64(),
        real["range"]["high"].as_f64(),
    ) {
        (Some(low), Some(high)) => (low, high),
        // Old references have no bounds: their single mean/sd band is
        // display_only legacy, and a single source keeps the old verdict.
        _ => (
            real["mean"].as_f64().unwrap_or(0.0) - real["sd"].as_f64().unwrap_or(0.0),
            real["mean"].as_f64().unwrap_or(0.0) + real["sd"].as_f64().unwrap_or(0.0),
        ),
    };
    let touching = real["bounds"].as_array().map_or(cov.cop, |bounds| {
        bounds
            .iter()
            .filter(|b| {
                b["role"].as_str() != Some("cross-check")
                    && b["low"].as_f64().is_some_and(|lo| lo <= env.high)
                    && b["high"].as_f64().is_some_and(|hi| env.low <= hi)
            })
            .count()
    });
    let covered = env.low <= high && low <= env.high && (cov.support_sources < 2 || touching >= 2);
    (covered, cov.cop, touching, cov.support_sources)
}

fn parse_seeds(s: &str) -> Result<(u64, u64), String> {
    let (a, b) = s.split_once("..").ok_or("--seeds is A..B (inclusive)")?;
    let a: u64 = a.parse().map_err(|_| "--seeds: A is not a number")?;
    let b: u64 = b.parse().map_err(|_| "--seeds: B is not a number")?;
    if b < a {
        return Err("--seeds: B is before A".into());
    }
    Ok((a, b))
}

/// The diagnostic banner: a range is a reading of the match, never a rule.
fn print_notes(no_envelope: bool) {
    println!(
        "Reference ranges are unions of equally weighted source intervals; display ± is display_only."
    );
    if no_envelope {
        println!(
            "--no-envelope: Mid/Normal only; the tactic envelope is not measured in this run."
        );
    } else {
        println!(
            "The tactic envelope is min..max of the per-match means on the fixed 3x3 grid (both sides, same seeds): a diagnosis, not a constraint."
        );
    }
    println!(
        "A tactic gives tendencies: the player in the scene still chooses the act. cop counts real truth intervals holding the printed Mid/Normal value; coverage asks the envelope to meet the real union with >=2 truth sources when the bundle declares >=2."
    );
    println!(
        "coverage is diagnostic, not a constraint: uncovered means investigate the behaviour with partita vera and LUNA, not correct the number."
    );
}

fn run_compare(args: &[String]) -> Result<(), String> {
    let path = value(args, "--reference").ok_or("--reference is required")?;
    let reference: serde_json::Value = read(path)?;
    let (first, last) = parse_seeds(value(args, "--seeds").unwrap_or("42..71"))?;
    let played = (first..=last)
        .map(engine::play)
        .collect::<Result<Vec<_>, _>>()?;
    let ours = summarise(&played);
    // `--no-envelope` plays only the Mid/Normal baseline: a full-season
    // sample (380 seeds) without paying nine times for the tactic grid.
    let no_envelope = args.iter().any(|a| a == "--no-envelope");
    let grid = if no_envelope {
        Vec::new()
    } else {
        engine::play_grid(first, last)?
    };
    println!(
        "{} ({} matches)  vs  engine {} (seeds {first}..{last}, {} matches)",
        reference["label"].as_str().unwrap_or("reference"),
        reference["matches"],
        ds_match::SIM_VERSION,
        ours.matches
    );
    print_notes(no_envelope);
    println!(
        "{:<26} {:>9} {:>8} {:>9} {:>8} {:>8} {:>8} {:>8}  coverage (diagnostic)",
        "metric", "union mid", "± half", "engine", "±", "ratio", "env low", "env high"
    );
    for m in Metric::ALL {
        let real = &reference["metrics"][m.key()];
        let (rm, rs) = match (
            real["range"]["low"].as_f64(),
            real["range"]["high"].as_f64(),
        ) {
            (Some(low), Some(high)) => (Some(f64::midpoint(low, high)), Some((high - low) / 2.0)),
            // Old references have no bounds; their band is display only.
            _ => (real["mean"].as_f64(), real["sd"].as_f64()),
        };
        let comparable = real["comparable"]
            .as_bool()
            .unwrap_or_else(|| m.comparable());
        let e = ours.stat(m).ok_or("missing metric")?;
        let ratio = match rm {
            Some(x) if x.abs() > 1e-9 => format!("{:.2}", round3(e.mean / x)),
            _ => "-".into(),
        };
        let env = if grid.is_empty() {
            engine::envelope(std::iter::once(e.mean))
        } else {
            engine::envelope(
                grid.iter()
                    .map(|s| s.stat(m).expect("every metric is summarised").mean),
            )
        };
        let verdict_text = if comparable {
            let (covered, cop, touching, sources) = verdict(real, e.mean, env);
            format!(
                "  cop={cop}/{sources} touch={touching} {}",
                if covered { "covered" } else { "uncovered" }
            )
        } else {
            "  (not comparable)".to_owned()
        };
        println!(
            "{:<26} {:>9} {:>8} {:>9.2} {:>8.2} {:>8} {:>8.2} {:>8.2}{}",
            m.key(),
            rm.map_or_else(|| "-".into(), |x| format!("{x:.2}")),
            rs.map_or_else(|| "-".into(), |x| format!("{x:.2}")),
            e.mean,
            e.sd,
            ratio,
            env.low,
            env.high,
            verdict_text
        );
    }
    for m in Metric::ALL {
        let real = &reference["metrics"][m.key()];
        if real["comparable"]
            .as_bool()
            .unwrap_or_else(|| m.comparable())
        {
            continue;
        }
        let note = real["note"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| m.note());
        if !note.is_empty() {
            println!("{}: {}", m.key(), note);
        }
    }
    Ok(())
}

struct TraceJsonlSink {
    file: Option<std::io::BufWriter<std::fs::File>>,
    digest_sink: Option<std::sync::Arc<std::sync::Mutex<Option<ds_match::trace::TraceDigest>>>>,
    no_trace: bool,
}

impl TraceJsonlSink {
    fn new(
        file: Option<std::fs::File>,
        digest_sink: Option<std::sync::Arc<std::sync::Mutex<Option<ds_match::trace::TraceDigest>>>>,
        no_trace: bool,
    ) -> Self {
        Self {
            file: file.map(std::io::BufWriter::new),
            digest_sink,
            no_trace,
        }
    }

    fn write_line(&mut self, line: &str) {
        if let Some(ref mut file) = self.file {
            writeln!(file, "{line}").unwrap();
        }
    }
}

impl ds_match::trace::TraceSink for TraceJsonlSink {
    fn on_decision(&mut self, record: ds_match::trace::DecisionRecord) {
        if self.no_trace {
            return;
        }
        let line = serde_json::to_string(&record)
            .map_err(|e| e.to_string())
            .unwrap();
        self.write_line(&line);
    }

    fn on_execution(&mut self, record: ds_match::trace::ExecutionRecordV2) {
        if self.no_trace {
            return;
        }
        let line = serde_json::to_string(&record)
            .map_err(|e| e.to_string())
            .unwrap();
        self.write_line(&line);
    }

    fn on_resolved(&mut self, record: ds_match::trace::ResolvedRecord) {
        if self.no_trace {
            return;
        }
        let line = serde_json::to_string(&record)
            .map_err(|e| e.to_string())
            .unwrap();
        self.write_line(&line);
    }

    fn on_match_end(&mut self, digest: ds_match::trace::TraceDigest) {
        let line = serde_json::to_string(&digest).unwrap();
        self.write_line(&line);
        if let Some(ref sink) = self.digest_sink {
            *sink.lock().unwrap() = Some(digest);
        }
    }
}

fn run_trace(args: &[String]) -> Result<(), String> {
    let match_path = value(args, "--match").ok_or("--match is required")?;
    let out_trace = value(args, "--output-trace");
    let no_trace = args.iter().any(|a| a == "--no-trace");

    if no_trace && out_trace.is_some() {
        return Err("--no-trace and --output-trace are mutually exclusive".into());
    }

    if !no_trace && out_trace.is_none() {
        return Err("--output-trace is required unless --no-trace is set".into());
    }

    let out_digest = value(args, "--output-digest");
    let (first, last) = parse_seeds(value(args, "--seeds").unwrap_or("42..51"))?;

    // Load the match fixture (can be Match or MatchSave)
    let match_bytes = std::fs::read(match_path).map_err(|e| format!("{match_path}: {e}"))?;
    // Try to load as MatchSave first (what ds-demo saves), then fall back to Match
    let match_: Match = match ds_match::MatchSave::from_bytes(&match_bytes) {
        Ok(save) => save.match_,
        Err(_) => serde_json::from_slice(&match_bytes).map_err(|e| format!("{match_path}: {e}"))?,
    };

    let config = MatchConfig::default();

    let trace_file = if no_trace {
        None
    } else {
        let out_trace = out_trace.unwrap();
        Some(
            std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(out_trace)
                .map_err(|e| format!("{out_trace}: {e}"))?,
        )
    };

    let digest_sink = if out_digest.is_some() {
        Some(std::sync::Arc::new(std::sync::Mutex::new(None)))
    } else {
        None
    };

    let trace_sink = if trace_file.is_some() || out_digest.is_some() {
        let sink = TraceJsonlSink::new(trace_file, digest_sink.clone(), no_trace);
        Some(std::sync::Arc::new(std::sync::Mutex::new(
            Box::new(sink) as Box<dyn TraceSink>
        )))
    } else {
        None
    };

    for seed in first..=last {
        let _result =
            ds_match::simulate_from_seed_with_trace(&match_, seed, config, trace_sink.clone());
    }

    if no_trace {
        println!("Trace disabled (--no-trace)");
    } else {
        println!("Trace written to {:?}", out_trace.unwrap());
    }

    if let Some(digest_path) = out_digest {
        let digest = digest_sink
            .unwrap()
            .lock()
            .unwrap()
            .take()
            .ok_or("Digest not generated")?;
        std::fs::write(digest_path, serde_json::to_string(&digest).unwrap())
            .map_err(|e| format!("{digest_path}: {e}"))?;
        println!("Digest written to {digest_path}");
    }
    Ok(())
}

/// A field of a JSON object as a string, or the error naming the line.
fn field_str<'a>(value: &'a serde_json::Value, key: &str, line: usize) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| format!("line {line}: missing string field {key:?}"))
}

/// A field of a JSON object as a u64, or the error naming the line.
fn field_u64(value: &serde_json::Value, key: &str, line: usize) -> Result<u64, String> {
    value
        .get(key)
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| format!("line {line}: missing integer field {key:?}"))
}

/// Checks the trace invariants on a JSONL file (ADR-123).
///
/// One seed or many: records are keyed by `(seed, action_id)`, so a file
/// written over `--seeds A..B` is checked as a whole.
///
/// # Errors
///
/// Returns the first violation: a launched action resolved zero or twice, a
/// resolution without its launch, a resolution earlier than its launch, an
/// `error` outcome, or an option linked to an absent or mismatched offer.
fn run_validate_trace(args: &[String]) -> Result<(), String> {
    let path = value(args, "--trace").ok_or("--trace is required")?;
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let text = String::from_utf8(bytes).map_err(|e| format!("{path}: {e}"))?;

    let stats = TraceStats::parse(&text, path)?;
    println!(
        "trace ok: {} decisions, {} launched, {} resolved, {} offered zones",
        stats.decisions,
        stats.launched.len(),
        stats.resolved.len(),
        stats.offers
    );
    Ok(())
}

struct TraceStats {
    decisions: usize,
    options: usize,
    eligible_options: usize,
    linked_options: usize,
    offers: usize,
    launched: BTreeMap<(u64, String), (u64, u64)>, // (seed, action_id) -> (count, tick)
    resolved: BTreeMap<(u64, String), (u64, String, u64)>, // (seed, action_id) -> (count, outcome, tick)
    outcomes: BTreeMap<String, usize>,
}

impl TraceStats {
    #[allow(clippy::too_many_lines)]
    fn parse(text: &str, path: &str) -> Result<Self, String> {
        let mut s = Self {
            decisions: 0,
            options: 0,
            eligible_options: 0,
            linked_options: 0,
            offers: 0,
            launched: BTreeMap::new(),
            resolved: BTreeMap::new(),
            outcomes: BTreeMap::new(),
        };

        for (index, line) in text.lines().enumerate() {
            let line_no = index + 1;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let record: serde_json::Value =
                serde_json::from_str(line).map_err(|e| format!("{path}:{line_no}: {e}"))?;

            if record.get("execution").is_some() {
                let seed = field_u64(&record, "seed", line_no)?;
                let action_id = field_str(&record, "action_id", line_no)?.to_string();
                let tick = field_u64(&record, "tick", line_no)?;
                let outcome = record
                    .get("execution")
                    .and_then(|e| e.get("outcome"))
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| format!("line {line_no}: execution without outcome"))?;
                if outcome == "launched" {
                    let entry = s.launched.entry((seed, action_id)).or_insert((0, tick));
                    entry.0 += 1;
                    entry.1 = entry.1.min(tick);
                }
            } else if record.get("options").is_some() {
                s.decisions += 1;
                let decision_id = field_str(&record, "decision_id", line_no)?.to_string();
                let actor = field_str(&record, "actor", line_no)?;
                let mut zone_targets: BTreeMap<String, String> = BTreeMap::new();
                for zone in record
                    .get("offered_zones")
                    .and_then(serde_json::Value::as_array)
                    .map_or(&[][..], Vec::as_slice)
                {
                    let offer_id = field_str(zone, "offer_id", line_no)?;
                    let offered_by = field_str(zone, "offered_by", line_no)?;
                    let role = field_str(zone, "offered_by_role", line_no)?;
                    if role.is_empty() {
                        return Err(format!(
                            "line {line_no}: offered zone {offer_id} has no role"
                        ));
                    }
                    if offered_by == actor {
                        return Err(format!(
                            "line {line_no}: {decision_id} offers to itself ({offer_id})"
                        ));
                    }
                    if zone_targets
                        .insert(offer_id.to_string(), offered_by.to_string())
                        .is_some()
                    {
                        return Err(format!(
                            "line {line_no}: duplicate offer_id {offer_id} in {decision_id}"
                        ));
                    }
                    s.offers += 1;
                }
                for option in record
                    .get("options")
                    .and_then(serde_json::Value::as_array)
                    .map_or(&[][..], Vec::as_slice)
                {
                    s.options += 1;
                    let Some(offer_id) = option.get("offer_id").and_then(serde_json::Value::as_str)
                    else {
                        continue;
                    };
                    s.eligible_options += 1;
                    let Some(offered_by) = zone_targets.get(offer_id) else {
                        return Err(format!(
                            "line {line_no}: option links to absent offer {offer_id} in {decision_id}"
                        ));
                    };
                    let target = option
                        .get("target")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("");
                    if offered_by != target {
                        return Err(format!(
                            "line {line_no}: option {offer_id} targets {target} but the offer is {offered_by}"
                        ));
                    }
                    let kind = field_str(option, "kind", line_no)?;
                    if !(kind.starts_with("Pass(") || kind.starts_with("Loft(")) {
                        return Err(format!(
                            "line {line_no}: {kind} cannot derive from an offered zone"
                        ));
                    }
                    s.linked_options += 1;
                }
            } else if record.get("outcome").is_some() {
                let seed = field_u64(&record, "seed", line_no)?;
                let action_id = field_str(&record, "action_id", line_no)?.to_string();
                let tick = field_u64(&record, "tick", line_no)?;
                let outcome = field_str(&record, "outcome", line_no)?;
                if outcome == "error" {
                    return Err(format!(
                        "line {line_no}: action {action_id} resolved as error"
                    ));
                }
                *s.outcomes.entry(outcome.to_string()).or_default() += 1;
                let entry = s
                    .resolved
                    .entry((seed, action_id))
                    .or_insert_with(|| (0, outcome.to_string(), tick));
                entry.0 += 1;
            }
        }

        for ((seed, action_id), (count, _)) in &s.launched {
            if *count != 1 {
                return Err(format!(
                    "seed {seed}: action {action_id} launched {count} times"
                ));
            }
        }
        for ((seed, action_id), (count, _, _)) in &s.resolved {
            if *count != 1 {
                return Err(format!(
                    "seed {seed}: action {action_id} resolved {count} times"
                ));
            }
        }
        for ((seed, action_id), (_, _, resolved_at)) in &s.resolved {
            let Some((_, launched_at)) = s.launched.get(&(*seed, action_id.clone())) else {
                return Err(format!(
                    "seed {seed}: action {action_id} resolved but never launched"
                ));
            };
            if resolved_at < launched_at {
                return Err(format!(
                    "seed {seed}: action {action_id} resolved at {resolved_at} before launch at {launched_at}"
                ));
            }
        }
        for (seed, action_id) in s.launched.keys() {
            if !s.resolved.contains_key(&(*seed, action_id.clone())) {
                return Err(format!(
                    "seed {seed}: action {action_id} launched but never resolved"
                ));
            }
        }

        Ok(s)
    }
}

/// Generates the Baseline B v1 report from validated trace JSONL files.
/// Returns the report as a string, or an error message.
fn generate_baseline_b_report(paths: &[String]) -> Result<String, String> {
    if paths.is_empty() {
        return Err("--trace is required (one or more JSONL files)".into());
    }

    let mut total_stats = TraceStats {
        decisions: 0,
        options: 0,
        eligible_options: 0,
        linked_options: 0,
        offers: 0,
        launched: BTreeMap::new(),
        resolved: BTreeMap::new(),
        outcomes: BTreeMap::new(),
    };
    let mut out = String::new();
    writeln!(out, "Baseline B v1 Report").map_err(|e| e.to_string())?;
    writeln!(out, "====================").map_err(|e| e.to_string())?;
    writeln!(out).map_err(|e| e.to_string())?;

    for path in paths {
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        let text = String::from_utf8(bytes).map_err(|e| format!("{path}: {e}"))?;
        let stats = TraceStats::parse(&text, path)?;

        total_stats.decisions += stats.decisions;
        total_stats.options += stats.options;
        total_stats.eligible_options += stats.eligible_options;
        total_stats.linked_options += stats.linked_options;
        total_stats.offers += stats.offers;

        for (k, v) in stats.launched {
            if total_stats.launched.insert(k.clone(), v).is_some() {
                return Err(format!(
                    "duplicate action_id {} (seed {}) across files",
                    k.1, k.0
                ));
            }
        }
        for (k, v) in stats.resolved {
            if total_stats.resolved.insert(k.clone(), v).is_some() {
                return Err(format!(
                    "duplicate action_id {} (seed {}) across files",
                    k.1, k.0
                ));
            }
        }
        for (outcome, count) in stats.outcomes {
            *total_stats.outcomes.entry(outcome).or_default() += count;
        }
    }

    writeln!(out, "Total Decisions: {}", total_stats.decisions).map_err(|e| e.to_string())?;
    writeln!(out, "Total Options:   {}", total_stats.options).map_err(|e| e.to_string())?;
    writeln!(out, "Total Offers:    {}", total_stats.offers).map_err(|e| e.to_string())?;
    writeln!(out).map_err(|e| e.to_string())?;
    if total_stats.eligible_options > 0 {
        #[allow(clippy::cast_precision_loss)]
        let coverage =
            (total_stats.linked_options as f64 / total_stats.eligible_options as f64) * 100.0;
        writeln!(
            out,
            "Offer Linkage Coverage: {:.2}% ({}/{})",
            coverage, total_stats.linked_options, total_stats.eligible_options
        )
        .map_err(|e| e.to_string())?;
    } else {
        writeln!(out, "Offer Linkage Coverage: N/A (0 eligible options)")
            .map_err(|e| e.to_string())?;
    }
    writeln!(out).map_err(|e| e.to_string())?;
    writeln!(out, "Actions Launched: {}", total_stats.launched.len()).map_err(|e| e.to_string())?;
    writeln!(out, "Actions Resolved: {}", total_stats.resolved.len()).map_err(|e| e.to_string())?;
    writeln!(out).map_err(|e| e.to_string())?;
    writeln!(out, "Resolution Outcomes:").map_err(|e| e.to_string())?;
    let mut outcomes: Vec<_> = total_stats.outcomes.iter().collect();
    outcomes.sort_by(|a, b| b.1.cmp(a.1));
    for (outcome, count) in outcomes {
        #[allow(clippy::cast_precision_loss)]
        let share = (*count as f64 / total_stats.resolved.len() as f64) * 100.0;
        writeln!(out, "  - {outcome:<15}: {count:>6} ({share:.2}%)").map_err(|e| e.to_string())?;
    }

    Ok(out)
}

fn run_baseline_b(args: &[String]) -> Result<(), String> {
    let paths: Vec<String> = values(args, "--trace")
        .into_iter()
        .map(String::from)
        .collect();
    let report = generate_baseline_b_report(&paths)?;
    print!("{report}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn real_with(bounds: &[Value]) -> Value {
        json!({
            "mean": 10.0,
            "sd": 1.0,
            "range": { "low": 8.0, "high": 12.0 },
            "bounds": bounds,
        })
    }

    /// The envelope must meet the real union with two truth sources, and
    /// `cop` is the historical count on the Mid/Normal value alone.
    #[test]
    fn coverage_needs_two_truth_sources_and_ignores_cross_checks() {
        let real = real_with(&[
            json!({ "source": "a", "role": "truth", "low": 9.5, "high": 10.5 }),
            json!({ "source": "b", "role": "truth", "low": 8.0, "high": 12.0 }),
            json!({ "source": "totals", "role": "cross-check", "low": 29.0, "high": 31.0 }),
        ]);
        let (covered, cop, touching, sources) = verdict(
            &real,
            11.0,
            engine::Envelope {
                low: 10.5,
                high: 11.0,
            },
        );
        assert!(covered);
        assert_eq!(cop, 1);
        assert_eq!(touching, 2);
        assert_eq!(sources, 2);

        let (covered, cop, touching, _) = verdict(
            &real,
            11.0,
            engine::Envelope {
                low: 11.0,
                high: 13.0,
            },
        );
        assert!(!covered, "only one truth source supports the meeting");
        assert_eq!(cop, 1);
        assert_eq!(touching, 1);

        let (covered, cop, touching, _) = verdict(
            &real,
            30.0,
            engine::Envelope {
                low: 29.5,
                high: 30.5,
            },
        );
        assert!(!covered, "a cross-check is not a real range");
        assert_eq!(cop, 0);
        assert_eq!(touching, 0);
    }

    #[test]
    fn one_source_keeps_the_historical_verdict() {
        let real = json!({ "mean": 10.0, "sd": 1.0 });
        let (covered, cop, _, sources) = verdict(
            &real,
            10.0,
            engine::Envelope {
                low: 10.8,
                high: 11.2,
            },
        );
        assert!(covered);
        assert_eq!(cop, 1);
        assert_eq!(sources, 1);
    }

    /// A subset of the fixed grid has an envelope inside the full one:
    /// dropping a tactic can never earn a verdict the whole grid lacks.
    #[test]
    fn dropping_a_tactic_cannot_earn_a_verdict() {
        let full = engine::Envelope {
            low: 0.0,
            high: 20.0,
        };
        let subset = engine::Envelope {
            low: 5.0,
            high: 9.0,
        };
        for (low, high) in [(1.0, 3.0), (5.5, 8.5), (9.0, 11.0), (19.0, 21.0)] {
            let real = real_with(&[
                json!({ "role": "truth", "low": low, "high": high }),
                json!({ "role": "truth", "low": low, "high": high }),
            ]);
            let (whole, _, _, _) = verdict(&real, 10.0, full);
            let (part, _, _, _) = verdict(&real, 10.0, subset);
            assert!(!part || whole, "an envelope inside the grid cannot win");
        }
    }

    #[test]
    fn no_trace_is_mutually_exclusive_with_output_trace() {
        let args = vec![
            "trace".to_owned(),
            "--match".to_owned(),
            "dummy".to_owned(),
            "--no-trace".to_owned(),
            "--output-trace".to_owned(),
            "trace.jsonl".to_owned(),
        ];
        assert!(run_trace(&args).is_err());
    }

    #[test]
    fn trace_without_output_trace_or_no_trace_fails() {
        let args = vec!["trace".to_owned(), "--match".to_owned(), "dummy".to_owned()];
        assert!(run_trace(&args).is_err());
    }

    fn write_tmp(content: &str) -> std::path::PathBuf {
        let name = format!(
            "ds-reference-validate-trace-test-{}.tmp",
            uuid::Uuid::new_v4()
        );
        let p = std::env::temp_dir().join(name);
        std::fs::write(&p, content).unwrap();
        p
    }

    fn clean_tmp(p: &std::path::Path) {
        let _ = std::fs::remove_file(p);
    }

    /// Malformed JSON must fail validation, not produce a partial report.
    #[test]
    fn validate_trace_rejects_malformed_json() {
        let bad = "{ not valid json";
        let p = write_tmp(bad);
        let err = run_validate_trace(&["--trace".to_owned(), p.to_string_lossy().to_string()]);
        clean_tmp(&p);
        assert!(err.is_err(), "expected error on malformed JSON, got ok");
        let msg = err.unwrap_err();
        assert!(
            msg.contains("line 1"),
            "error should mention line number: {msg}"
        );
    }

    /// Missing required fields (seed, `action_id`, tick) must fail validation.
    #[test]
    fn validate_trace_rejects_missing_required_fields() {
        let records = [
            // valid decision record
            json!({
                "decision_id": "abc", "seed": 42, "possession_seq": 0, "tick": 100,
                "actor": "1:0", "side": "home", "perception": {}, "offered_zones": [],
                "options": [], "choice": {}, "chosen_option_id": "opt1"
            }),
            // execution with missing seed
            json!({
                "action_id": "act1", "tick": 101, "execution": { "outcome": "launched" }
            }),
        ];
        let text = records
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let p = write_tmp(&text);
        let err = run_validate_trace(&["--trace".to_owned(), p.to_string_lossy().to_string()]);
        clean_tmp(&p);
        assert!(err.is_err(), "expected error on missing seed");
    }

    /// Duplicate `action_id` in launched actions must be rejected.
    #[test]
    fn validate_trace_rejects_duplicate_launched() {
        let records = [
            json!({
                "action_id": "act1", "seed": 42, "tick": 100,
                "execution": { "outcome": "launched" }
            }),
            json!({
                "action_id": "act1", "seed": 42, "tick": 101,
                "execution": { "outcome": "launched" }
            }),
            json!({
                "action_id": "act1", "seed": 42, "tick": 102,
                "outcome": "received"
            }),
        ];
        let text = records
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let p = write_tmp(&text);
        let err = run_validate_trace(&["--trace".to_owned(), p.to_string_lossy().to_string()]);
        clean_tmp(&p);
        assert!(err.is_err(), "expected error on duplicate launched");
        let msg = err.unwrap_err();
        assert!(
            msg.contains("launched 2 times"),
            "error should name the count: {msg}"
        );
    }

    /// `error` outcome must be rejected (reserved value, no runtime emitter).
    #[test]
    fn validate_trace_rejects_error_outcome() {
        let records = [
            json!({
                "action_id": "act1", "seed": 42, "tick": 100,
                "execution": { "outcome": "launched" }
            }),
            json!({
                "action_id": "act1", "seed": 42, "tick": 101,
                "outcome": "error"
            }),
        ];
        let text = records
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let p = write_tmp(&text);
        let err = run_validate_trace(&["--trace".to_owned(), p.to_string_lossy().to_string()]);
        clean_tmp(&p);
        assert!(err.is_err(), "expected error on error outcome");
        let msg = err.unwrap_err();
        assert!(
            msg.contains("resolved as error"),
            "error should name the outcome: {msg}"
        );
    }

    /// Resolution without a corresponding launch must be rejected.
    #[test]
    fn validate_trace_rejects_resolved_without_launch() {
        let records = [json!({
            "action_id": "act1", "seed": 42, "tick": 100,
            "outcome": "received"
        })];
        let text = records
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let p = write_tmp(&text);
        let err = run_validate_trace(&["--trace".to_owned(), p.to_string_lossy().to_string()]);
        clean_tmp(&p);
        assert!(err.is_err(), "expected error on orphan resolution");
        let msg = err.unwrap_err();
        assert!(
            msg.contains("resolved but never launched"),
            "error should name the missing launch: {msg}"
        );
    }

    /// Resolution before its launch must be rejected.
    #[test]
    fn validate_trace_rejects_resolved_before_launch() {
        let records = [
            json!({
                "action_id": "act1", "seed": 42, "tick": 101,
                "execution": { "outcome": "launched" }
            }),
            json!({
                "action_id": "act1", "seed": 42, "tick": 100,
                "outcome": "received"
            }),
        ];
        let text = records
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let p = write_tmp(&text);
        let err = run_validate_trace(&["--trace".to_owned(), p.to_string_lossy().to_string()]);
        clean_tmp(&p);
        assert!(err.is_err(), "expected error on resolution before launch");
        let msg = err.unwrap_err();
        assert!(
            msg.contains("before launch"),
            "error should mention timing: {msg}"
        );
    }

    /// Action launched but never resolved must be rejected.
    #[test]
    fn validate_trace_rejects_unresolved_launch() {
        let records = [json!({
            "action_id": "act1", "seed": 42, "tick": 100,
            "execution": { "outcome": "launched" }
        })];
        let text = records
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let p = write_tmp(&text);
        let err = run_validate_trace(&["--trace".to_owned(), p.to_string_lossy().to_string()]);
        clean_tmp(&p);
        assert!(err.is_err(), "expected error on unresolved launch");
        let msg = err.unwrap_err();
        assert!(
            msg.contains("launched but never resolved"),
            "error should name the missing resolution: {msg}"
        );
    }

    /// Baseline B: determinism — two runs on the same input produce identical output.
    #[test]
    fn baseline_b_is_deterministic() {
        let records = [
            json!({
                "action_id": "act1", "seed": 42, "tick": 100,
                "execution": { "outcome": "launched" }
            }),
            json!({
                "action_id": "act1", "seed": 42, "tick": 101,
                "outcome": "received"
            }),
            json!({
                "action_id": "act2", "seed": 42, "tick": 200,
                "execution": { "outcome": "launched" }
            }),
            json!({
                "action_id": "act2", "seed": 42, "tick": 201,
                "outcome": "intercepted"
            }),
        ];
        let text = records
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let p = write_tmp(&text);
        let out1 = generate_baseline_b_report(&[p.to_string_lossy().to_string()]).unwrap();
        let out2 = generate_baseline_b_report(&[p.to_string_lossy().to_string()]).unwrap();
        clean_tmp(&p);
        assert_eq!(out1, out2, "output must be identical across runs");
    }

    /// Baseline B: error outcome must be reported when it appears.
    #[test]
    fn baseline_b_reports_error_outcome() {
        let records = [
            json!({
                "action_id": "act1", "seed": 42, "tick": 100,
                "execution": { "outcome": "launched" }
            }),
            json!({
                "action_id": "act1", "seed": 42, "tick": 101,
                "outcome": "error"
            }),
        ];
        let text = records
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let p = write_tmp(&text);
        let err = generate_baseline_b_report(&[p.to_string_lossy().to_string()]);
        clean_tmp(&p);
        assert!(err.is_err(), "error outcome must cause failure");
        let msg = err.unwrap_err();
        assert!(
            msg.contains("error"),
            "error should name the outcome: {msg}"
        );
    }

    /// Baseline B: missing input file must fail without producing a partial report.
    #[test]
    fn baseline_b_missing_input_fails() {
        let p = std::env::temp_dir().join("nonexistent-baseline-b-test.tmp");
        let err = generate_baseline_b_report(&[p.to_string_lossy().to_string()]);
        assert!(err.is_err(), "missing input must fail");
        let msg = err.unwrap_err();
        // Accept any localized "file not found" message - just verify it contains the path
        assert!(
            msg.contains(&p.to_string_lossy().to_string()),
            "error should mention the missing file path: {msg}"
        );
    }

    /// Baseline B: valid input produces a report with per-seed and aggregate counts.
    #[test]
    fn baseline_b_reports_per_seed_and_aggregate() {
        let records = [
            json!({
                "decision_id": "d1", "seed": 42, "possession_seq": 0, "tick": 100,
                "actor": "1:0", "side": "home", "perception": {}, "offered_zones": [
                    { "offer_id": "z1", "offered_by": "2:0", "offered_by_role": "fwd" }
                ],
                "options": [
                    { "offer_id": "z1", "kind": "Pass(fwd)", "target": "2:0" }
                ],
                "choice": {}, "chosen_option_id": "opt1"
            }),
            json!({
                "action_id": "act1", "seed": 42, "tick": 101,
                "execution": { "outcome": "launched" }
            }),
            json!({
                "action_id": "act1", "seed": 42, "tick": 102,
                "outcome": "received"
            }),
        ];
        let text = records
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let p = write_tmp(&text);
        let out = generate_baseline_b_report(&[p.to_string_lossy().to_string()]).unwrap();
        clean_tmp(&p);
        assert!(
            out.contains("Total Decisions"),
            "report must contain total decisions"
        );
        assert!(
            out.contains("Total Options"),
            "report must contain total options"
        );
        assert!(
            out.contains("Actions Launched"),
            "report must contain launched count"
        );
        assert!(
            out.contains("Actions Resolved"),
            "report must contain resolved count"
        );
        assert!(
            out.contains("received"),
            "report must contain outcome counts"
        );
    }
}
