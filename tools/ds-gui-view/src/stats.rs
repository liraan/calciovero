//! The match's statistics as they stand at the playhead (plane B).
//!
//! Counted from the record and its event chain, never adjusted (A5-bis).
//! The view only counts; what the numbers mean is said by the host, in words.

use ds_core::ids::{ActorId, PlayerId};
use ds_match::TickRecord;
use ds_stats::{EventType, MatchEvent};

/// One side's count so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideStats {
    /// Ticks with a man of this side carrying the ball.
    pub possession_ticks: u32,
    /// Shots.
    pub shots: u16,
    /// Shots on target.
    pub on_target: u16,
    /// Passes tried.
    pub passes: u16,
    /// Passes completed.
    pub passes_complete: u16,
    /// Tackles.
    pub tackles: u16,
    /// Interceptions.
    pub interceptions: u16,
    /// Saves.
    pub saves: u16,
    /// Corners.
    pub corners: u16,
    /// Fouls.
    pub fouls: u16,
}

impl SideStats {
    /// The share of the possession, 0 to 100, against `other`.
    #[must_use]
    pub fn possession_share(&self, other: &Self) -> u32 {
        let all = self.possession_ticks + other.possession_ticks;
        if all == 0 {
            50
        } else {
            u32::try_from(u64::from(self.possession_ticks) * 100 / u64::from(all)).unwrap_or(100)
        }
    }

    /// The share of passes completed, 0 to 100 (`None` before the first).
    #[must_use]
    pub fn pass_accuracy(&self) -> Option<u32> {
        (self.passes > 0).then(|| u32::from(self.passes_complete) * 100 / u32::from(self.passes))
    }
}

/// Both sides' count at one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LiveStats {
    /// The home side.
    pub home: SideStats,
    /// The away side.
    pub away: SideStats,
}

fn side_of(id: PlayerId) -> bool {
    id.slot() < 100
}

/// The running count for every record, so the playhead reads it at once.
pub(crate) fn running(records: &[TickRecord], events: &[MatchEvent]) -> Vec<LiveStats> {
    let mut now = LiveStats::default();
    let mut out = Vec::with_capacity(records.len());
    for r in records {
        if let Some(c) = r.carrier {
            let s = if side_of(c) {
                &mut now.home
            } else {
                &mut now.away
            };
            s.possession_ticks += 1;
        }
        for e in events.get(r.events.clone()).unwrap_or(&[]) {
            let Some(ActorId::Player(p)) = e.actor else {
                continue;
            };
            let s = if side_of(p) {
                &mut now.home
            } else {
                &mut now.away
            };
            let flag = |k: &str| e.fields.get(k).and_then(serde_json::Value::as_bool) == Some(true);
            match e.event_type {
                EventType::Shot => {
                    s.shots += 1;
                    if flag("on_target") {
                        s.on_target += 1;
                    }
                }
                EventType::Pass => {
                    s.passes += 1;
                    if flag("complete") {
                        s.passes_complete += 1;
                    }
                }
                EventType::Tackle => s.tackles += 1,
                EventType::Interception => s.interceptions += 1,
                EventType::Save => s.saves += 1,
                EventType::Corner => s.corners += 1,
                EventType::Foul => s.fouls += 1,
                _ => {}
            }
        }
        out.push(now);
    }
    out
}
