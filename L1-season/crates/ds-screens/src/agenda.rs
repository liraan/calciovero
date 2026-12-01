//! The agenda screen (ADR-129, ADR-131): what waits on the human coach and
//! what happened to his club, as data; the commands it can send.

use ds_career::{Absence, Career, CareerError, Decision, News, StopOn};
use serde::Serialize;

/// What the agenda shows today.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AgendaScreen {
    /// The season's day.
    pub day: u32,
    /// The human club's name.
    pub club: String,
    /// Whether a line-up waits to be given.
    pub waiting: bool,
    /// Whether the season is over.
    pub over: bool,
    /// The open decisions first, then the club's news.
    pub items: Vec<Item>,
}

/// One line of the agenda, as data: the words are in [`crate::words`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Item {
    /// A line-up to give by `by_day`, with the men the assistant leaves out.
    Lineup {
        /// The last day it can be given.
        by_day: u32,
        /// The home club's name.
        home: String,
        /// The away club's name.
        away: String,
        /// The men left out of the assistant's proposal, and why.
        left_out: Vec<LeftOut>,
    },
    /// One of his matches was played.
    Result {
        /// The day.
        day: u32,
        /// The home club's name.
        home: String,
        /// The away club's name.
        away: String,
        /// Home goals, away goals.
        score: (u32, u32),
    },
    /// One of his men was injured.
    Injury {
        /// The day.
        day: u32,
        /// The man's name.
        player: String,
        /// The day he is available again.
        back_on: u32,
    },
    /// One of his men was banned.
    Ban {
        /// The day.
        day: u32,
        /// The man's name.
        player: String,
        /// The matches he misses.
        matches: u32,
    },
    /// Nothing waits and nothing happened.
    Nothing {
        /// The day.
        day: u32,
    },
}

/// A man the assistant's proposal leaves out.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LeftOut {
    /// His name.
    pub player: String,
    /// Why he is out.
    pub why: Why,
    /// How tired he looks, `[0, 1]`, as his coach sees it.
    pub tired: f64,
}

/// Why a man is out of the proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Why {
    /// Serving a ban.
    Banned,
    /// Injured.
    Injured,
    /// Rested after the last match.
    Rested,
}

/// The names a screen shows, read once from the career.
struct Names {
    clubs: Vec<ds_world::Club>,
    squad: Vec<ds_career::SquadMan>,
}

impl Names {
    fn of(career: &Career) -> Self {
        Self {
            clubs: career.clubs(),
            squad: career.squad(),
        }
    }

    fn club(&self, id: u32) -> String {
        self.clubs
            .iter()
            .find(|k| k.id == id)
            .map_or_else(|| format!("club {id}"), |k| k.name.clone())
    }

    fn man(&self, id: u32) -> String {
        self.squad
            .iter()
            .find(|m| m.id == id)
            .map_or_else(|| format!("no. {id}"), |m| m.name.clone())
    }

    fn decision(&self, d: &Decision) -> Item {
        let Decision::Lineup { fixture, left, .. } = d;
        Item::Lineup {
            by_day: fixture.day,
            home: self.club(fixture.home),
            away: self.club(fixture.away),
            left_out: left
                .iter()
                .map(|l| LeftOut {
                    player: self.man(l.player),
                    why: match l.why {
                        Absence::Banned => Why::Banned,
                        Absence::Injured => Why::Injured,
                        Absence::Rested => Why::Rested,
                    },
                    tired: l.tired,
                })
                .collect(),
        }
    }

    fn news(&self, n: &News) -> Item {
        match n {
            News::Result(f) => Item::Result {
                day: f.day,
                home: self.club(f.home),
                away: self.club(f.away),
                score: f.score.unwrap_or((0, 0)),
            },
            News::Injury {
                day,
                player,
                back_on,
            } => Item::Injury {
                day: *day,
                player: self.man(*player),
                back_on: *back_on,
            },
            News::Ban {
                day,
                player,
                matches,
            } => Item::Ban {
                day: *day,
                player: self.man(*player),
                matches: *matches,
            },
        }
    }
}

impl Item {
    /// The day it is told on: the deadline of a decision, the day of news.
    #[must_use]
    pub const fn day(&self) -> u32 {
        match self {
            Self::Lineup { by_day, .. } => *by_day,
            Self::Result { day, .. }
            | Self::Injury { day, .. }
            | Self::Ban { day, .. }
            | Self::Nothing { day } => *day,
        }
    }
}

/// The agenda of `career` today: the open decisions first, then the news
/// since his last match.
#[must_use]
pub fn agenda(career: &Career) -> AgendaScreen {
    let names = Names::of(career);
    let a = career.agenda();
    let mut items: Vec<Item> = a.open.iter().map(|d| names.decision(d)).collect();
    items.extend(a.news.iter().map(|n| names.news(n)));
    if items.is_empty() {
        items.push(Item::Nothing { day: career.day() });
    }
    AgendaScreen {
        day: career.day(),
        club: names.club(career.club()),
        waiting: !a.open.is_empty(),
        over: career.is_over(),
        items,
    }
}

/// The post: the club's news of the whole season, oldest first, then the
/// decisions still open (the phone's post, ADR-129).
#[must_use]
pub fn post(career: &Career) -> Vec<Item> {
    let names = Names::of(career);
    let mut items: Vec<Item> = career.news().iter().map(|n| names.news(n)).collect();
    items.extend(career.agenda().open.iter().map(|d| names.decision(d)));
    items
}

/// Gives the assistant's proposal as it is, if a line-up waits; the agenda
/// after it.
///
/// # Errors
/// When the career refuses the line-up.
pub fn accept_proposal(career: &mut Career) -> Result<AgendaScreen, CareerError> {
    if let Some(Decision::Lineup { proposal, .. }) = career.agenda().open.first().cloned() {
        career.give_lineup(&proposal.places, proposal.block, proposal.width)?;
    }
    Ok(agenda(career))
}

/// Lets time run to the next decision or the news he stops for; the agenda
/// after it.
///
/// # Errors
/// When a day of the season fails to run.
pub fn continue_to_next_decision(career: &mut Career) -> Result<AgendaScreen, CareerError> {
    if !career.is_over() {
        career.run_until(StopOn::default())?;
    }
    Ok(agenda(career))
}
