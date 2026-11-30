//! Season realism (decision Y): the shipped world's first series played
//! whole by the engine, against real Serie A seasons.
//!
//! `cargo run --release -p ds-standings --example season_realism -- 42..44`
//!
//! The real side is `L1-season/reference/serie-a-seasons.json`
//! (openfootball, CC0; `tools/ds-reference/probes/openfootball_seasons.py`).
//! For each statistic: the real mean ± SD across seasons, the engine's mean
//! across the seeds, and whether it falls inside. A diagnosis, never a
//! number to tune (A5-bis): an uncovered row is a cause to find.

use std::collections::BTreeMap;
use std::path::Path;

use ds_season::Season;
use ds_season_api::{MATCH_PLAYED, SeasonPlugin};

/// One season's statistics, as the real side counts them.
#[derive(Debug, Default, Clone, Copy)]
struct Stats {
    first_points: f64,
    last_points: f64,
    home_win_share: f64,
    draw_share: f64,
    away_win_share: f64,
    goals_per_match: f64,
}

const KEYS: [&str; 6] = [
    "first_points",
    "last_points",
    "home_win_share",
    "draw_share",
    "away_win_share",
    "goals_per_match",
];

impl Stats {
    const fn get(&self, k: usize) -> f64 {
        match k {
            0 => self.first_points,
            1 => self.last_points,
            2 => self.home_win_share,
            3 => self.draw_share,
            4 => self.away_win_share,
            _ => self.goals_per_match,
        }
    }
}

fn play(seed: u64) -> Stats {
    let pack = ds_world::Pack::v1();
    let clubs = pack.series[0].clubs;
    let plugins: Vec<Box<dyn SeasonPlugin>> = vec![
        Box::new(ds_standings::Standings::default()),
        Box::new(ds_matchday::Matchday::new(pack.clone())),
        Box::new(ds_coach::Coach::new(pack.clone())),
        Box::new(ds_calendar::Calendar::default()),
        Box::new(ds_roster::Roster::new(pack.clone())),
        Box::new(ds_world::World::new(pack.clone())),
        Box::new(ds_body::Body::new(pack.clone())),
        Box::new(ds_discipline::Discipline::default()),
        Box::new(ds_week::WeekPlugin::new(pack)),
    ];
    let mut s = Season::new(seed, ds_calendar::season_days(clubs), plugins).expect("valid cards");
    s.run_to_end().expect("the season runs");
    let get = |e: &ds_season_api::SeasonEvent, k: &str| {
        e.fields
            .iter()
            .find(|(f, _)| f == k)
            .and_then(|(_, v)| v.parse::<u32>().ok())
    };
    let mut points: BTreeMap<u32, u32> = BTreeMap::new();
    let (mut n, mut home, mut draw, mut away, mut goals) = (0u32, 0u32, 0u32, 0u32, 0u32);
    for e in s.events().iter().filter(|e| e.kind == MATCH_PLAYED) {
        let (Some(h), Some(a), Some(hg), Some(ag)) = (
            get(e, "home"),
            get(e, "away"),
            get(e, "home_goals"),
            get(e, "away_goals"),
        ) else {
            continue;
        };
        n += 1;
        goals += hg + ag;
        let (ph, pa) = match hg.cmp(&ag) {
            std::cmp::Ordering::Greater => {
                home += 1;
                (3, 0)
            }
            std::cmp::Ordering::Less => {
                away += 1;
                (0, 3)
            }
            std::cmp::Ordering::Equal => {
                draw += 1;
                (1, 1)
            }
        };
        *points.entry(h).or_default() += ph;
        *points.entry(a).or_default() += pa;
    }
    let n = f64::from(n.max(1));
    Stats {
        first_points: f64::from(points.values().copied().max().unwrap_or(0)),
        last_points: f64::from(points.values().copied().min().unwrap_or(0)),
        home_win_share: f64::from(home) / n,
        draw_share: f64::from(draw) / n,
        away_win_share: f64::from(away) / n,
        goals_per_match: f64::from(goals) / n,
    }
}

fn main() {
    let arg = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "42..42".to_string());
    let (a, b) = arg.split_once("..").unwrap_or((&arg, &arg));
    let (first, last): (u64, u64) = (a.parse().unwrap_or(42), b.parse().unwrap_or(42));
    let reference =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reference/serie-a-seasons.json");
    let real: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(reference).expect("the reference"))
            .expect("valid reference");
    let played: Vec<Stats> = (first..=last)
        .map(|seed| {
            let s = play(seed);
            eprintln!("seed {seed}: {s:?}");
            s
        })
        .collect();
    #[allow(clippy::cast_precision_loss)]
    let count = played.len().max(1) as f64;
    println!(
        "season realism: engine (seeds {first}..{last}, {} seasons) against {}",
        played.len(),
        real["source"].as_str().unwrap_or("?")
    );
    println!("statistic          real mean     ± sd    engine   in band");
    let mut covered = 0;
    for (k, key) in KEYS.iter().enumerate() {
        let mean = real["summary"][key]["mean"].as_f64().unwrap_or(f64::NAN);
        let sd = real["summary"][key]["sd"].as_f64().unwrap_or(f64::NAN);
        let engine = played.iter().map(|s| s.get(k)).sum::<f64>() / count;
        let inside = (engine - mean).abs() <= sd;
        covered += usize::from(inside);
        println!(
            "{key:16} {mean:11.3} {sd:8.3} {engine:9.3}   {}",
            if inside { "yes" } else { "no" }
        );
    }
    println!(
        "{covered} of {} in band (top scorer's goals: not measured yet)",
        KEYS.len()
    );
}
