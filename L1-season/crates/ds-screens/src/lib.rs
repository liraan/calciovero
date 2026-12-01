//! What every screen shows of the career, read once (ADR-131).
//!
//! The career (`ds-career`, plane B) answers; this crate turns its answers
//! into typed snapshots, one a screen, and offers the commands a screen can
//! send. The words are apart (`words`). Every GUI — the desktop, the phone,
//! any other toolkit — shows snapshots and sends commands; no rule of the
//! game, no number and no sentence is computed in a screen.

pub mod agenda;
pub mod words;

pub use agenda::{
    AgendaScreen, Item, LeftOut, Why, accept_proposal, agenda, continue_to_next_decision, post,
};

#[cfg(test)]
mod tests {
    use super::*;
    use ds_career::Career;
    use ds_world::Pack;

    /// Twin (ADR-131): the same career gives the same agenda, read twice;
    /// the first day waits on the line-up with both clubs named, and once it
    /// is given and time runs, the result is among the items.
    #[test]
    fn the_agenda_is_read_once_and_the_same() {
        let mut c = Career::new(Pack::v1(), 42, 0).expect("career");
        let first = agenda(&c);
        assert_eq!(first, agenda(&c), "the same career, the same snapshot");
        assert!(first.waiting, "the first line-up waits");
        assert!(
            matches!(&first.items[0], Item::Lineup { home, away, .. } if !home.is_empty() && !away.is_empty()),
            "{:?}",
            first.items
        );
        accept_proposal(&mut c).expect("the proposal is given");
        let after = continue_to_next_decision(&mut c).expect("time runs");
        assert!(after.day > first.day, "time ran");
        assert!(
            after.items.iter().any(|i| matches!(i, Item::Result { .. })),
            "the result is news: {:?}",
            after.items
        );
    }

    /// The words of an item are the table's, not the snapshot's: a result
    /// reads with both names and the score.
    #[test]
    fn a_result_reads_with_both_names_and_the_score() {
        let item = Item::Result {
            day: 1,
            home: "Home".to_string(),
            away: "Away".to_string(),
            score: (2, 1),
        };
        let w = words::line(&item);
        assert_eq!(w.what, "Result");
        assert_eq!(w.detail, "Home 2 – 1 Away");
    }
}
