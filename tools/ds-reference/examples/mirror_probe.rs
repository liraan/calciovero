#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: a match and its mirror. The same men play the
//! same match with the sides swapped (the home squad becomes the away one
//! and the other way round, each man keeping his identity in the vault) and
//! the kick-off toss turned, so the same team kicks off. A symmetric engine
//! plays the mirror as the original rotated by 180 degrees: each man's
//! position at a tick is the rotation of his position in the original. The
//! first tick where they part, and how far, says where the asymmetry is.

use ds_core::ids::PlayerId;

fn main() {
    let seed: u64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(42);
    // `reflect`: compare with the x-reflection (the engine's own convention:
    // the width of a place is the same for both sides) instead of the
    // 180-degree rotation.
    let reflect = std::env::args().any(|a| a == "reflect");
    let m = ds_fixtures::match_fixture(seed).unwrap();
    let (l, w) = (
        i32::from(m.pitch.length_m) * 100,
        i32::from(m.pitch.width_m) * 100,
    );
    let shift = |p: &ds_model::Player, to: u32| {
        let mut q = p.clone();
        q.id = PlayerId::new(to, 0);
        q
    };
    // The mirror: the away squad plays at home (slots 0..), the home squad
    // away (slots 100..); each slot is keyed to the man who played there.
    let mut mm = m.clone();
    let mut keys_m: Vec<(PlayerId, PlayerId)> = Vec::new();
    let mut keys_mm: Vec<(PlayerId, PlayerId)> = Vec::new();
    let mut roles: Vec<(PlayerId, String)> = Vec::new();
    mm.home = m.away.clone();
    mm.away = m.home.clone();
    for (list_mm, list_m, base) in [
        (&mut mm.home.players, &m.away.players, 0u32),
        (&mut mm.away.players, &m.home.players, 100u32),
    ] {
        for (i, p) in list_m.iter().enumerate() {
            let slot = base + i as u32;
            list_mm[i] = shift(p, slot);
            keys_mm.push((PlayerId::new(slot, 0), p.id));
        }
    }
    for (list_mm, list_m, base) in [
        (&mut mm.home.bench, &m.away.bench, 0u32),
        (&mut mm.away.bench, &m.home.bench, 100u32),
    ] {
        for (i, p) in list_m.iter().enumerate() {
            let slot = base + 20 + i as u32;
            list_mm[i] = shift(p, slot);
            keys_mm.push((PlayerId::new(slot, 0), p.id));
        }
    }
    for p in m
        .home
        .players
        .iter()
        .chain(m.away.players.iter())
        .chain(m.home.bench.iter())
        .chain(m.away.bench.iter())
    {
        keys_m.push((p.id, p.id));
        roles.push((p.id, p.role.as_str().to_string()));
    }
    mm.tosses.kick_off_home = !m.tosses.kick_off_home;
    mm.home.substitutions.clear();
    mm.away.substitutions.clear();
    let mut m0 = m.clone();
    m0.home.substitutions.clear();
    m0.away.substitutions.clear();
    let cfg = ds_match::MatchConfig::default();
    let (r0, rec0) = ds_match::simulate_keyed_recorded(&m0, seed, &keys_m, &roles, cfg);
    let (r1, rec1) = ds_match::simulate_keyed_recorded(&mm, seed, &keys_mm, &roles, cfg);
    println!(
        "seed {seed}: original {}-{}, mirror {}-{} (mirror home = original away)",
        r0.score.home, r0.score.away, r1.score.home, r1.score.away
    );
    // identity of each slot in each match
    let ident0 = |p: PlayerId| p;
    let ident1 = |p: PlayerId| keys_mm.iter().find(|(s, _)| *s == p).map_or(p, |(_, i)| *i);
    let mut reported = 0;
    for (t0, t1) in rec0.iter().zip(rec1.iter()) {
        let mut worst = (0i32, None);
        for a in &t0.agents {
            let id = ident0(a.id);
            let Some(b) = t1.agents.iter().find(|b| ident1(b.id) == id) else {
                continue;
            };
            let mirrored = (
                l - b.position.0,
                if reflect {
                    b.position.1
                } else {
                    w - b.position.1
                },
            );
            let d = (a.position.0 - mirrored.0)
                .abs()
                .max((a.position.1 - mirrored.1).abs());
            if d > worst.0 {
                worst = (d, Some((id, a.position, mirrored)));
            }
        }
        let ball_d = (t0.ball.position.0 - (l - t1.ball.position.0)).abs().max(
            (t0.ball.position.1
                - if reflect {
                    t1.ball.position.1
                } else {
                    w - t1.ball.position.1
                })
            .abs(),
        );
        if worst.0 > 0 || ball_d > 0 {
            println!(
                "tick {} ({:?} {}s): worst man {:?} by {} cm, ball by {} cm; carriers {:?} / {:?}",
                t0.tick,
                t0.half,
                t0.half_seconds,
                worst.1.map(|(id, a, b)| (id.slot(), a, b)),
                worst.0,
                ball_d,
                t0.carrier.map(|c| c.slot()),
                t1.carrier.map(|c| ident1(c).slot())
            );
            reported += 1;
            if reported >= 8 {
                break;
            }
        }
    }
    if reported == 0 {
        println!("the mirror is exact for the whole match");
    }
}
