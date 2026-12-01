//! The agenda (ADR-129, L1 ring 7): the week as a flow, not a mailbox.
//!
//! What the human coach must decide, each with its deadline and the
//! assistant's proposal with its why (principles 1 and 2 of
//! `L1-COACH-STUDY.md` §2.6), and the news of his club since his last
//! match, to read when he wants. Time runs until something he chose to be
//! stopped for happens (principle 8). A view of the season's events (plane
//! B): it changes nothing in the season, and reads no characteristic.

use ds_season_api::{INPUT_GIVEN, MATCH_PLAYED, SeasonEvent};

use crate::{Career, CareerError, Fixture, field, tired_now};

/// Why a man is not in the assistant's eleven.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absence {
    /// He is serving a ban (`ds-discipline`).
    Banned,
    /// He is injured on the match day (`ds-body`).
    Injured,
    /// He played the last match and the assistant rests him: available,
    /// left out by the coach's own choice.
    Rested,
}

/// A man the assistant's eleven leaves out that the human coach may miss:
/// who, why, and how tired he looks this morning (0 fresh to 1 spent).
#[derive(Debug, Clone, PartialEq)]
pub struct Left {
    /// His identity.
    pub player: u32,
    /// Why he is out.
    pub why: Absence,
    /// What he carries this morning, as the coach sees it.
    pub tired: f64,
}

/// A decision the human coach has to take, with its deadline.
#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    /// The line-up of his next match: the assistant's proposal and why.
    Lineup {
        /// The match.
        fixture: Fixture,
        /// The assistant's proposal (`Career::proposal`).
        proposal: ds_coach::Lineup,
        /// The men his proposal leaves out of the eleven that played last,
        /// or who cannot play.
        left: Vec<Left>,
    },
}

impl Decision {
    /// The last day it can be taken: it is taken before that day is played.
    #[must_use]
    pub const fn deadline(&self) -> u32 {
        match self {
            Self::Lineup { fixture, .. } => fixture.day,
        }
    }
}

/// Something that happened to the human club, told once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum News {
    /// One of his matches was played.
    Result(Fixture),
    /// One of his men was injured, back on `back_on`.
    Injury {
        /// The day.
        day: u32,
        /// The man.
        player: u32,
        /// The day he is available again.
        back_on: u32,
    },
    /// One of his men was banned.
    Ban {
        /// The day.
        day: u32,
        /// The man.
        player: u32,
        /// The matches he misses.
        matches: u32,
    },
}

impl News {
    /// The day it happened.
    #[must_use]
    pub const fn day(&self) -> u32 {
        match self {
            Self::Result(f) => f.day,
            Self::Injury { day, .. } | Self::Ban { day, .. } => *day,
        }
    }
}

/// The agenda: the decisions open, the news since the last match.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Agenda {
    /// What must be decided, the nearest deadline first.
    pub open: Vec<Decision>,
    /// What happened to the club since (and including) its last match, in
    /// the order told.
    pub news: Vec<News>,
}

/// What stops time when the human coach lets the days run (principle 8).
/// Each is his choice; a decision left open is never passed over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct StopOn {
    /// An injury to one of his men.
    pub injury: bool,
    /// A ban to one of his men.
    pub ban: bool,
    /// Each of his matches, once played.
    pub result: bool,
}

impl Default for StopOn {
    /// Stop for everything: the honest default, nothing passes unseen.
    fn default() -> Self {
        Self {
            injury: true,
            ban: true,
            result: true,
        }
    }
}

impl StopOn {
    const fn stops_for(self, n: &News) -> bool {
        match n {
            News::Result(_) => self.result,
            News::Injury { .. } => self.injury,
            News::Ban { .. } => self.ban,
        }
    }
}

impl Career {
    /// The men of the human club.
    fn own_men(&self) -> Vec<u32> {
        ds_roster::make_squad(&self.pack, self.seed, self.club)
            .into_iter()
            .map(|p| p.id)
            .collect()
    }

    /// Whether the human coach has given his line-up for `day`.
    fn lineup_given(&self, day: u32) -> bool {
        self.season.events().iter().any(|e| {
            e.kind == INPUT_GIVEN
                && e.fields.iter().any(|(k, v)| k == "input" && v == "lineup")
                && field(e, "day") == Some(day)
        })
    }

    /// The eleven the club played in its last match, from the announced
    /// line-ups (`ds-coach`).
    fn last_eleven(&self) -> Vec<u32> {
        let club = self.club.to_string();
        self.season
            .events()
            .iter()
            .rev()
            .find(|e| {
                e.kind == ds_coach::LINEUP_ANNOUNCED
                    && e.fields.iter().any(|(k, v)| k == "club" && *v == club)
            })
            .and_then(|e| e.fields.iter().find(|(k, _)| k == "places"))
            .map(|(_, v)| {
                v.split(',')
                    .filter_map(|x| x.parse().ok())
                    .take(ds_coach::XI.len())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The agenda now (ADR-129).
    #[must_use]
    pub fn agenda(&self) -> Agenda {
        let mut open = Vec::new();
        if let (Some(fixture), Some(proposal)) = (self.next_fixture(), self.proposal()) {
            if !self.lineup_given(fixture.day) {
                let events = self.season.events();
                let tired = tired_now(events);
                let banned = ds_discipline::banned_now(events);
                let injured = ds_body::injured_on(events, fixture.day);
                let eleven: Vec<u32> = proposal
                    .places
                    .iter()
                    .take(ds_coach::XI.len())
                    .copied()
                    .collect();
                let last = self.last_eleven();
                let mut left: Vec<Left> = Vec::new();
                for id in self.own_men() {
                    let why = if banned.contains(&id) {
                        Absence::Banned
                    } else if injured.contains(&id) {
                        Absence::Injured
                    } else if last.contains(&id) && !eleven.contains(&id) {
                        Absence::Rested
                    } else {
                        continue;
                    };
                    left.push(Left {
                        player: id,
                        why,
                        tired: tired.get(&id).copied().unwrap_or(0.0),
                    });
                }
                open.push(Decision::Lineup {
                    fixture,
                    proposal,
                    left,
                });
            }
        }
        open.sort_by_key(Decision::deadline);
        Agenda {
            open,
            news: self.news_since(self.last_match_day()),
        }
    }

    /// Every piece of the club's news this season, in the order told: the
    /// post every screen shows (ADR-061: one core, every screen).
    #[must_use]
    pub fn news(&self) -> Vec<News> {
        self.news_since(None)
    }

    /// The day of the club's last match played, if any.
    fn last_match_day(&self) -> Option<u32> {
        self.fixtures()
            .into_iter()
            .filter(|f| f.score.is_some() && (f.home == self.club || f.away == self.club))
            .map(|f| f.day)
            .max()
    }

    /// The club's news told on `from` or later (all of them with `None`).
    fn news_since(&self, from: Option<u32>) -> Vec<News> {
        let men = self.own_men();
        let from = from.unwrap_or(0);
        let fixtures = self.fixtures();
        let mut out = Vec::new();
        for e in self.season.events().iter().filter(|e| e.day >= from) {
            if let Some(n) = self.news_of(e, &men, &fixtures) {
                out.push(n);
            }
        }
        out
    }

    fn news_of(&self, e: &SeasonEvent, men: &[u32], fixtures: &[Fixture]) -> Option<News> {
        let own = |id: Option<u32>| id.filter(|p| men.contains(p));
        if e.kind == MATCH_PLAYED {
            let (home, away) = (field(e, "home")?, field(e, "away")?);
            if home != self.club && away != self.club {
                return None;
            }
            return fixtures
                .iter()
                .find(|f| f.day == e.day && f.home == home && f.away == away)
                .cloned()
                .map(News::Result);
        }
        if e.kind == ds_body::INJURY {
            return Some(News::Injury {
                day: e.day,
                player: own(field(e, "player"))?,
                back_on: field(e, "back_on")?,
            });
        }
        if e.kind == ds_discipline::SUSPENSION {
            return Some(News::Ban {
                day: e.day,
                player: own(field(e, "player"))?,
                matches: field(e, "matches")?,
            });
        }
        None
    }

    /// Lets the days run until the human coach has something to see or to
    /// do (principle 8): a decision whose deadline is the next day to play,
    /// or news he chose to be stopped for. Returns the news that stopped
    /// it, empty when a decision did or the season ended.
    ///
    /// # Errors
    ///
    /// A [`CareerError`] if a plugin fails.
    pub fn run_until(&mut self, stop: StopOn) -> Result<Vec<News>, CareerError> {
        loop {
            if self.is_over() {
                return Ok(Vec::new());
            }
            let due = self
                .agenda()
                .open
                .iter()
                .any(|d| d.deadline() <= self.season.day());
            if due {
                return Ok(Vec::new());
            }
            let day = self.season.day();
            self.advance()?;
            let seen: Vec<News> = self
                .news_since(Some(day))
                .into_iter()
                .filter(|n| n.day() == day && stop.stops_for(n))
                .collect();
            if !seen.is_empty() {
                return Ok(seen);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::pack;

    /// The line-up is on the agenda, with the assistant's own proposal, until
    /// the human coach gives it; then nothing is open.
    #[test]
    fn the_line_up_waits_on_the_agenda_until_given() {
        let mut career = Career::new(pack(4), 42, 1).expect("a career");
        let agenda = career.agenda();
        let [
            Decision::Lineup {
                fixture, proposal, ..
            },
        ] = agenda.open.as_slice()
        else {
            panic!("one decision, the line-up: {:?}", agenda.open);
        };
        assert_eq!(Some(proposal), career.proposal().as_ref());
        assert_eq!(Some(fixture), career.next_fixture().as_ref());
        let places = proposal.places.clone();
        career.give_lineup(&places, 1, 1).expect("taken");
        assert_eq!(career.agenda().open, Vec::<Decision>::new());
    }

    /// The club's news reads a ban and an injury of its own men, with the
    /// matches he misses and the day he is back; another club's man is not
    /// its news.
    #[test]
    fn a_ban_and_an_injury_of_his_own_men_are_his_news() {
        let career = Career::new(pack(4), 42, 1).expect("a career");
        let men = career.own_men();
        let other = ds_roster::make_squad(&career.pack, career.seed, 0)[0].id;
        let event = |kind: &str, player: u32, extra: (&str, &str)| SeasonEvent {
            day: 3,
            moment: ds_season_api::Moment::AfterMatch,
            plugin: "test",
            kind: kind.to_string(),
            fields: vec![
                ("player".to_string(), player.to_string()),
                (extra.0.to_string(), extra.1.to_string()),
            ],
        };
        let fixtures = career.fixtures();
        let read = |e: SeasonEvent| career.news_of(&e, &men, &fixtures);
        assert_eq!(
            read(event(ds_discipline::SUSPENSION, men[0], ("matches", "2"))),
            Some(News::Ban {
                day: 3,
                player: men[0],
                matches: 2
            })
        );
        assert_eq!(
            read(event(ds_body::INJURY, men[1], ("back_on", "9"))),
            Some(News::Injury {
                day: 3,
                player: men[1],
                back_on: 9
            })
        );
        assert_eq!(
            read(event(ds_discipline::SUSPENSION, other, ("matches", "1"))),
            None
        );
    }

    /// Principle 8: with nothing to stop for, time runs to the line-up's
    /// deadline and no further, the match not yet played; given, it runs
    /// on, and with results chosen it stops at the club's match, told.
    #[test]
    fn time_stops_at_the_decision_and_at_what_he_chose() {
        let mut career = Career::new(pack(4), 42, 1).expect("a career");
        let next = career.next_fixture().expect("a match");
        let none = StopOn {
            injury: false,
            ban: false,
            result: false,
        };
        assert_eq!(career.run_until(none).expect("runs"), Vec::<News>::new());
        assert_eq!(career.day(), next.day, "stopped on the deadline");
        assert_eq!(career.next_fixture(), Some(next.clone()), "not played");
        let places = career.proposal().expect("a proposal").places;
        career.give_lineup(&places, 1, 1).expect("taken");
        let only_results = StopOn {
            result: true,
            ..none
        };
        let seen = career.run_until(only_results).expect("runs");
        let [News::Result(played)] = seen.as_slice() else {
            panic!("stopped for the result: {seen:?}");
        };
        assert_eq!(
            (played.day, played.home, played.away),
            (next.day, next.home, next.away)
        );
        assert!(played.score.is_some());
        assert!(career.agenda().news.contains(&News::Result(played.clone())));
    }
}
