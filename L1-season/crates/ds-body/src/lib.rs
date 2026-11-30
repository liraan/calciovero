//! `ds-body` — the body plugin (`L1.md`, "Corpo", first ring; decision AB).
//!
//! It carries every player's fatigue and muscle damage from the final
//! whistle to the next kick-off, and recovers them each morning by the
//! share of what is left that the sources give (`L1-season/balance/
//! body.json`). It may be switched off (`Tier::Recommended`): then every
//! man starts fresh, as in a friendly. The muscle breaks when the day's
//! weighed damage reaches its limit (ADR-125); until the limit is set from
//! its source nobody is injured.

use std::collections::BTreeMap;

use ds_core::ids::PlayerId;
use ds_world::Pack;

use ds_season_api::{
    MATCH_PLAYED, Moment, PluginCard, PluginError, SeasonPlugin, SeasonWorld, Tier,
};
use serde::{Deserialize, Serialize};

const BODY_JSON: &str = include_str!("../../../balance/body.json");

/// The event told each morning of a matchday: every carried body, as
/// `identity:fatigue:damage`, comma-separated.
pub const BODIES_AT_KICK_OFF: &str = "BodiesAtKickOff";

/// The event of the load of a day's training on a club's men (`ds-week`),
/// in the `bodies` field: what each adds to his fatigue and damage.
pub const TRAINING_LOAD: &str = "TrainingLoad";

/// The event of a muscle that breaks (ADR-125): `player`, `cause`
/// (`load_match` or `load_training`), `days_out`, `back_on`.
pub const INJURY: &str = "Injury";

/// The event of the day an injured man is available again: `player`.
pub const RECOVERED: &str = "Recovered";

/// The field of `MatchPlayed` the matchday writes the bodies at the final
/// whistle in, the same form.
pub const BODIES_FIELD: &str = "bodies";

#[derive(Debug, Clone, Deserialize)]
struct BodyBalance {
    fatigue_recovery_hours: f64,
    damage_recovery_hours: f64,
    left_after_recovery: f64,
    /// The weighed damage at which the muscle breaks (ADR-125 §2, §6):
    /// unset until the source is verified, and then nobody breaks.
    #[serde(default)]
    muscle_limit: Option<f64>,
    /// The days out by how far the limit was passed (ADR-125 §5): pairs of
    /// (weighed damage over the limit, up to; days), in order.
    #[serde(default)]
    severity: Option<Vec<(f64, u32)>>,
}

impl BodyBalance {
    fn load() -> Self {
        serde_json::from_str(BODY_JSON).unwrap_or(Self {
            fatigue_recovery_hours: 72.0,
            damage_recovery_hours: 120.0,
            left_after_recovery: 0.1,
            muscle_limit: None,
            severity: None,
        })
    }

    /// The share of what is left after a day: the one that leaves
    /// `left_after_recovery` after `hours`.
    fn day_share(&self, hours: f64) -> f64 {
        ds_core::dmath::powf(self.left_after_recovery, 24.0 / hours.max(1.0))
    }
}

/// Whether a muscle carrying `damage` at the end of the day breaks, for a
/// body that weighs it by `weight` (ADR-125 §2): no dice.
#[must_use]
pub fn breaks(damage: f64, weight: f64, limit: f64) -> bool {
    damage * weight >= limit
}

/// The days out of a muscle broken `over` times its limit (ADR-125 §5):
/// the first class that holds it, the last one beyond.
#[must_use]
pub fn days_out(over: f64, severity: &[(f64, u32)]) -> u32 {
    severity
        .iter()
        .find(|(up_to, _)| over <= *up_to)
        .or_else(|| severity.last())
        .map_or(0, |(_, days)| *days)
}

/// The men out injured on `day`, from the season's events (ADR-125 §4).
#[must_use]
pub fn injured_on(events: &[ds_season_api::SeasonEvent], day: u32) -> Vec<u32> {
    let get = |e: &ds_season_api::SeasonEvent, k: &str| {
        e.fields
            .iter()
            .find(|(f, _)| f == k)
            .and_then(|(_, v)| v.parse::<u32>().ok())
    };
    let mut out: Vec<u32> = events
        .iter()
        .filter(|e| e.kind == INJURY && e.day <= day)
        .filter(|e| get(e, "back_on").is_some_and(|b| b > day))
        .filter_map(|e| get(e, "player"))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// A carried body.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Carried {
    /// Fatigue, 0 to 1.
    pub fatigue: f64,
    /// Muscle damage, 0 to 1.
    pub damage: f64,
}

/// Writes bodies as `identity:fatigue:damage`, comma-separated.
#[must_use]
pub fn write_bodies(bodies: &[(u32, f64, f64)]) -> String {
    bodies
        .iter()
        .map(|(id, f, d)| format!("{id}:{f:.4}:{d:.4}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Reads bodies back.
#[must_use]
pub fn read_bodies(text: &str) -> Vec<(u32, f64, f64)> {
    text.split(',')
        .filter_map(|b| {
            let mut it = b.split(':');
            Some((
                it.next()?.parse().ok()?,
                it.next()?.parse().ok()?,
                it.next()?.parse().ok()?,
            ))
        })
        .collect()
}

/// What the body plugin keeps between days once someone is injured.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Saved {
    carried: BTreeMap<u32, Carried>,
    #[serde(default)]
    out: BTreeMap<u32, u32>,
}

/// The body plugin.
#[derive(Debug, Default)]
pub struct Body {
    carried: BTreeMap<u32, Carried>,
    /// Who is out injured, with the day he is back.
    out: BTreeMap<u32, u32>,
    /// Who carried a load today, and from what.
    loaded: BTreeMap<u32, &'static str>,
    /// The world, to weigh each body (ADR-125 §3); without it nobody breaks.
    pack: Option<Pack>,
    weights: BTreeMap<u32, f64>,
}

impl Body {
    /// The body plugin of a world, which can weigh its men's muscles.
    #[must_use]
    pub fn new(pack: Pack) -> Self {
        Self {
            pack: Some(pack),
            ..Self::default()
        }
    }

    /// How `id`'s body weighs the day's damage: read where the vault is
    /// opened (ADR-112), never here.
    fn weight(&mut self, seed: u64, id: u32) -> Option<f64> {
        if let Some(w) = self.weights.get(&id) {
            return Some(*w);
        }
        let pack = self.pack.as_ref()?;
        let role = ds_roster::make_squad(pack, seed, id / 100)
            .into_iter()
            .find(|p| p.id == id)?
            .role;
        let player = PlayerId::new(id, 0);
        let w =
            ds_orchestrator::GroundTruth::for_world(seed, &[(player, role)]).muscle_weight(player);
        self.weights.insert(id, w);
        Some(w)
    }

    /// The evening: whoever was loaded today and whose weighed damage
    /// reaches the limit breaks (ADR-125 §2, §4-6).
    fn break_muscles(&mut self, w: &mut SeasonWorld<'_>) {
        let loaded = std::mem::take(&mut self.loaded);
        let b = BodyBalance::load();
        let (Some(limit), Some(severity)) = (b.muscle_limit, b.severity) else {
            return;
        };
        let today = w.day();
        for (id, cause) in loaded {
            if self.out.contains_key(&id) {
                continue;
            }
            let damage = self.of(id).damage;
            let Some(weight) = self.weight(w.seed(), id) else {
                continue;
            };
            if !breaks(damage, weight, limit) {
                continue;
            }
            let days = days_out(damage * weight / limit, &severity).max(1);
            let back_on = today + days;
            self.out.insert(id, back_on);
            w.emit(
                INJURY,
                &[
                    ("player", id.to_string()),
                    ("cause", cause.to_string()),
                    ("days_out", days.to_string()),
                    ("back_on", back_on.to_string()),
                ],
            );
        }
    }

    /// A player's carried body (fresh if never seen).
    #[must_use]
    pub fn of(&self, id: u32) -> Carried {
        self.carried.get(&id).copied().unwrap_or_default()
    }
}

impl SeasonPlugin for Body {
    fn card(&self) -> PluginCard {
        PluginCard {
            name: "body",
            version: "1",
            steps: &[Moment::DayStarted, Moment::AfterMatch, Moment::DayEnded],
            depends: &[],
            reads: &["matchday.result"],
            optional_reads: &[ds_season_api::OptionalRead {
                what: "body.training_load",
                without: "the days between matches weigh nothing",
            }],
            writes: &["body.state"],
            tier: Tier::Recommended,
            cost_us: 0,
            narrative: &[],
        }
    }

    fn run(&mut self, moment: Moment, w: &mut SeasonWorld<'_>) -> Result<(), PluginError> {
        match moment {
            Moment::DayStarted => {
                // The injured whose day has come are back (ADR-125 §4).
                let today = w.day();
                let back: Vec<u32> = self
                    .out
                    .iter()
                    .filter(|(_, b)| **b <= today)
                    .map(|(id, _)| *id)
                    .collect();
                for id in back {
                    self.out.remove(&id);
                    w.emit(RECOVERED, &[("player", id.to_string())]);
                }
                // The morning: what is left recovers by the day's share.
                let b = BodyBalance::load();
                let (fs, ds) = (
                    b.day_share(b.fatigue_recovery_hours),
                    b.day_share(b.damage_recovery_hours),
                );
                for c in self.carried.values_mut() {
                    c.fatigue *= fs;
                    c.damage *= ds;
                }
                self.carried
                    .retain(|_, c| c.fatigue > 1e-4 || c.damage > 1e-4);
                if !self.carried.is_empty() {
                    let all: Vec<(u32, f64, f64)> = self
                        .carried
                        .iter()
                        .map(|(id, c)| (*id, c.fatigue, c.damage))
                        .collect();
                    w.emit(BODIES_AT_KICK_OFF, &[("bodies", write_bodies(&all))]);
                }
            }
            Moment::DayEnded => {
                // The evening: the day's training weighs on the body
                // (ds-week, decision AB), on top of what is carried.
                let today = w.day();
                let loads: Vec<(u32, f64, f64)> = w
                    .events()
                    .iter()
                    .filter(|e| e.kind == TRAINING_LOAD && e.day == today)
                    .filter_map(|e| e.fields.iter().find(|(k, _)| k == BODIES_FIELD))
                    .flat_map(|(_, t)| read_bodies(t))
                    .collect();
                for (id, f, d) in loads {
                    let c = self.carried.entry(id).or_default();
                    c.fatigue = (c.fatigue + f).min(1.0);
                    c.damage = (c.damage + d).min(1.0);
                    self.loaded.entry(id).or_insert("load_training");
                }
                self.break_muscles(w);
            }
            Moment::AfterMatch => {
                let m = w
                    .current_match()
                    .ok_or_else(|| PluginError("AfterMatch with no match".into()))?;
                if m.kind != MATCH_PLAYED {
                    return Ok(());
                }
                if let Some((_, text)) = m.fields.iter().find(|(k, _)| k == BODIES_FIELD) {
                    for (id, f, d) in read_bodies(text) {
                        self.carried.insert(
                            id,
                            Carried {
                                fatigue: f,
                                damage: d,
                            },
                        );
                        self.loaded.insert(id, "load_match");
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn state(&self) -> String {
        if self.out.is_empty() {
            // The same state as before ADR-125 while nobody is injured.
            return serde_json::to_string(&self.carried).unwrap_or_default();
        }
        serde_json::to_string(&Saved {
            carried: self.carried.clone(),
            out: self.out.clone(),
        })
        .unwrap_or_default()
    }

    fn restore(&mut self, state: &str) -> Result<(), PluginError> {
        if state.is_empty() {
            return Ok(());
        }
        if let Ok(saved) = serde_json::from_str::<Saved>(state) {
            self.carried = saved.carried;
            self.out = saved.out;
            return Ok(());
        }
        self.carried =
            serde_json::from_str(state).map_err(|e| PluginError(format!("body state: {e}")))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{BodyBalance, breaks, days_out, read_bodies, write_bodies};
    use ds_calculator::duel::muscle_weight;

    /// Until its source is verified the limit is unset: nobody breaks
    /// (ADR-125 §6).
    #[test]
    fn the_muscle_limit_waits_for_its_source() {
        let b = BodyBalance::load();
        assert!(b.muscle_limit.is_none());
        assert!(b.severity.is_none());
    }

    /// The puppet test (ADR-125): the same day and damage on two bodies
    /// differing only in proneness, and the same body on two days differing
    /// only in the load. The limit is the test's own, not the game's.
    #[test]
    fn only_the_fragile_body_and_the_heavy_day_break() {
        let limit = 0.6;
        let (sturdy, fragile) = (muscle_weight(0.2), muscle_weight(0.8));
        assert!(!breaks(0.6, sturdy, limit));
        assert!(breaks(0.6, fragile, limit));
        assert!(!breaks(0.2, fragile, limit));
    }

    /// An injured man is out from the day he breaks until the day he is
    /// back, and only then (ADR-125 §4).
    #[test]
    fn the_injured_is_out_until_his_day() {
        let injury = ds_season_api::SeasonEvent {
            day: 10,
            moment: ds_season_api::Moment::DayEnded,
            plugin: "body",
            kind: super::INJURY.to_string(),
            fields: vec![
                ("player".into(), "305".into()),
                ("cause".into(), "load_match".into()),
                ("days_out".into(), "4".into()),
                ("back_on".into(), "14".into()),
            ],
        };
        let events = [injury];
        assert_eq!(super::injured_on(&events, 9), Vec::<u32>::new());
        assert_eq!(super::injured_on(&events, 10), vec![305]);
        assert_eq!(super::injured_on(&events, 13), vec![305]);
        assert_eq!(super::injured_on(&events, 14), Vec::<u32>::new());
    }

    /// The same excess gives the same days out, whoever the man.
    #[test]
    fn the_same_excess_gives_the_same_days() {
        let severity = [(1.1, 3), (1.3, 7), (1.8, 28), (9.0, 60)];
        assert_eq!(days_out(1.05, &severity), 3);
        assert_eq!(days_out(1.2, &severity), 7);
        assert_eq!(days_out(20.0, &severity), 60);
    }

    /// After the recovery time of the source a tenth is left; after a week
    /// a match's fatigue is gone.
    #[test]
    fn the_body_recovers_as_the_sources_say() {
        let b = BodyBalance::load();
        let f = ds_core::dmath::powf(b.day_share(b.fatigue_recovery_hours), 3.0);
        assert!((f - 0.1).abs() < 1e-6, "{f}");
        assert!(ds_core::dmath::powf(b.day_share(b.fatigue_recovery_hours), 7.0) < 0.01);
        assert!(b.day_share(b.damage_recovery_hours) > b.day_share(b.fatigue_recovery_hours));
        let text = write_bodies(&[(101, 0.5, 0.2)]);
        assert_eq!(read_bodies(&text), vec![(101, 0.5, 0.2)]);
    }
}
