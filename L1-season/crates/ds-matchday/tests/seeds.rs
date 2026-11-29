//! The seed of a match of the season is the world's plus its id (L0.03 §2.7).

use ds_calendar::Fixture;
use ds_coach::Today;
use ds_matchday::{Start, build};
use ds_world::Pack;

#[test]
fn two_matches_of_the_same_career_have_different_seeds() {
    let (pack, seed) = (Pack::v1(), 42);
    let home = ds_coach::choose(&pack, seed, 0, &Today::default());
    let away = ds_coach::choose(&pack, seed, 1, &Today::default());
    let start = Start::new();
    let fixture = |id| Fixture {
        id,
        matchday: id,
        day: id * 7,
        home: 0,
        away: 1,
    };
    let first = build(&pack, seed, &fixture(0), (&home, &away), &start).expect("first match");
    let second = build(&pack, seed, &fixture(1), (&home, &away), &start).expect("second match");
    assert_ne!(
        first.0.seed.raw(),
        seed,
        "a match is not the bare world seed"
    );
    assert_ne!(first.0.seed, second.0.seed);
}
