//! The screens' words (ADR-131): one table, in English as the whole
//! repository is; translations come later as separate files. A snapshot
//! carries data; an adapter asks here for the words of what it shows.

use crate::agenda::{Item, Why};

/// One agenda line in words: when, what, the detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// When: the deadline or the day.
    pub when: String,
    /// What: the decision or the news.
    pub what: String,
    /// The detail.
    pub detail: String,
}

/// The words of one agenda item.
#[must_use]
pub fn line(item: &Item) -> Line {
    let (when, what, detail) = match item {
        Item::Lineup {
            by_day,
            home,
            away,
            left_out,
        } => {
            let out: Vec<String> = left_out
                .iter()
                .map(|l| {
                    let why = match l.why {
                        Why::Banned => "suspended".to_string(),
                        Why::Injured => "injured".to_string(),
                        Why::Rested => format!("rested, tiredness {:.0}%", l.tired * 100.0),
                    };
                    format!("{} ({why})", l.player)
                })
                .collect();
            let detail = if out.is_empty() {
                "The assistant proposes the eleven of the last match.".to_string()
            } else {
                format!(
                    "The assistant proposes his line-up; left out: {}.",
                    out.join(", ")
                )
            };
            (
                format!("by day {by_day}"),
                format!("Line-up: {home} – {away}"),
                detail,
            )
        }
        Item::Result {
            day,
            home,
            away,
            score: (h, a),
        } => (
            format!("day {day}"),
            "Result".to_string(),
            format!("{home} {h} – {a} {away}"),
        ),
        Item::Injury {
            day,
            player,
            back_on,
        } => (
            format!("day {day}"),
            "Medical staff".to_string(),
            format!("{player} is injured, back on day {back_on}."),
        ),
        Item::Ban {
            day,
            player,
            matches,
        } => (
            format!("day {day}"),
            "Discipline".to_string(),
            format!("{player} is suspended for {matches} matches."),
        ),
        Item::Nothing { day } => (
            format!("day {day}"),
            "Nothing to decide".to_string(),
            String::new(),
        ),
    };
    Line { when, what, detail }
}

/// The screens' labels: the buttons and headings every GUI shows.
pub mod label {
    /// The button that gives the assistant's proposal.
    pub const ACCEPT_PROPOSAL: &str = "Accept the assistant's proposal";
    /// The button that lets time run to the next decision.
    pub const CONTINUE: &str = "Continue to the next decision ▸";
}
