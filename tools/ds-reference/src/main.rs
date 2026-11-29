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

use std::path::Path;
use std::process::ExitCode;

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
}
