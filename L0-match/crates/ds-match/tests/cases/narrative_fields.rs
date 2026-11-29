//! T (2026-11-02): the narrative reads the event fields.
//!
//! `NarrativeEntry` is presentation: it carries the rendered text and a
//! reference to the event. The substrate is the `MatchEvent`: a future
//! renderer reads it from the `EventChain`, not from a projection. These
//! tests assert both: the rendered text uses the fields, and the event
//! (the substrate) is still there, unmodified.

use ds_core::ids::{ActorId, EventId, MatchId, PlayerId};
use ds_core::time::GameInstant;
use ds_fixtures::match_fixture;
use ds_narrative::narrate;
use ds_stats::{EventChain, EventType, Half, MatchEvent};

fn ev(actor_slot: Option<u32>, event_type: EventType, fields: serde_json::Value) -> MatchEvent {
    MatchEvent {
        event_id: EventId::new(1, 0),
        match_id: MatchId::new(1, 0),
        actor: actor_slot.map(|s| ActorId::Player(PlayerId::new(s, 0))),
        half: Half::First,
        timestamp_minute: 10,
        timestamp_second: 0,
        minutes_played_cumulative: 10,
        event_type,
        fields,
        created_at: GameInstant::from_raw(10),
    }
}

#[test]
fn tackle_text_uses_from_field_and_event_keeps_it() {
    let m = match_fixture(42).expect("fixture");
    let mut chain = EventChain::new();
    // Defender (away, slot 105) tackles the attacker (home, slot 5).
    chain
        .try_append(ev(
            Some(105),
            EventType::Tackle,
            serde_json::json!({ "from": 5, "to": 105 }),
        ))
        .expect("append");
    let entries = narrate(&m, &chain);
    assert_eq!(entries.len(), 1);
    // The rendered text uses the field.
    assert!(
        entries[0].text.contains("Home 6"),
        "text: {}",
        entries[0].text
    );
    // The substrate (the event) still carries it: a future renderer reads this.
    let event = &chain.events()[0];
    assert_eq!(
        event.fields.get("from").and_then(serde_json::Value::as_u64),
        Some(5)
    );
    assert_eq!(
        event.fields.get("to").and_then(serde_json::Value::as_u64),
        Some(105)
    );
}

#[test]
fn shot_wide_when_not_on_target() {
    let m = match_fixture(42).expect("fixture");
    let mut chain = EventChain::new();
    chain
        .try_append(ev(
            Some(5),
            EventType::Shot,
            serde_json::json!({ "on_target": false }),
        ))
        .expect("append");
    let e = &narrate(&m, &chain)[0];
    assert!(e.text.contains("wide"), "text: {}", e.text);
    // The twin: the same shot on target is not wide.
    let mut on = EventChain::new();
    on.try_append(ev(
        Some(5),
        EventType::Shot,
        serde_json::json!({ "on_target": true }),
    ))
    .expect("append");
    let e = &narrate(&m, &on)[0];
    assert!(!e.text.contains("wide"), "text: {}", e.text);
}

#[test]
fn duel_lost_when_winner_is_not_actor() {
    let m = match_fixture(42).expect("fixture");
    let mut chain = EventChain::new();
    // Actor is home 5; winner is home 7. The actor lost.
    chain
        .try_append(ev(
            Some(5),
            EventType::Duel,
            serde_json::json!({ "winner_slot": 7 }),
        ))
        .expect("append");
    let e = &narrate(&m, &chain)[0];
    assert!(e.text.contains("loses"), "text: {}", e.text);
}

#[test]
fn a_loose_duel_is_not_written_as_a_win() {
    let m = match_fixture(42).expect("fixture");
    // The carrier is the nominal winner of his own loose duel (ADR-086).
    let mut won = EventChain::new();
    won.try_append(ev(
        Some(5),
        EventType::Duel,
        serde_json::json!({ "winner_slot": 5 }),
    ))
    .expect("append");
    let won_text = narrate(&m, &won)[0].text.clone();
    assert!(won_text.contains("wins"), "text: {won_text}");

    // Twin: same actor, same winner, only `loose` changes.
    let mut loose = EventChain::new();
    loose
        .try_append(ev(
            Some(5),
            EventType::Duel,
            serde_json::json!({ "winner_slot": 5, "loose": true }),
        ))
        .expect("append");
    let text = &narrate(&m, &loose)[0].text;
    assert!(text.contains("loose ball"), "text: {text}");
    assert!(!text.contains("wins"), "text: {text}");
}

#[test]
fn instruction_forms_are_told_from_their_own_fields() {
    let m = match_fixture(42).expect("fixture");
    let told = |fields: serde_json::Value| {
        let mut chain = EventChain::new();
        chain
            .try_append(ev(None, EventType::Instruction, fields))
            .expect("append");
        narrate(&m, &chain)[0].text.clone()
    };

    // All four at the same minute and side: the fields, not a '?' template,
    // decide the words.
    let quick = told(serde_json::json!({ "side": "home", "quick": "more_pressing", "on": true }));
    assert!(quick.contains("more_pressing"), "text: {quick}");
    assert!(quick.contains(" on "), "text: {quick}");
    assert!(!quick.contains('?'), "text: {quick}");

    let transitions = told(serde_json::json!({
        "side": "home", "lost": "counter_press", "won": "counter"
    }));
    assert!(transitions.contains("counter_press"), "text: {transitions}");
    assert!(transitions.contains("counter"), "text: {transitions}");
    assert!(!transitions.contains('?'), "text: {transitions}");

    let board = told(serde_json::json!({ "side": "home", "board": true }));
    assert!(board.contains("board"), "text: {board}");
    assert!(!board.contains('?'), "text: {board}");

    let substitution = told(serde_json::json!({ "side": "home", "off": 5, "on": 6 }));
    assert!(substitution.contains("Home 7"), "text: {substitution}");
    assert!(substitution.contains("Home 6"), "text: {substitution}");
    assert!(!substitution.contains('?'), "text: {substitution}");
}

#[test]
fn missing_fields_falls_back() {
    let m = match_fixture(42).expect("fixture");
    let mut chain = EventChain::new();
    chain
        .try_append(ev(Some(5), EventType::Tackle, serde_json::json!({})))
        .expect("append");
    let e = &narrate(&m, &chain)[0];
    assert!(e.text.contains("tackles in the"), "text: {}", e.text);
}

#[test]
fn old_json_without_new_fields_deserializes() {
    // `NarrativeEntry` is presentation: four fields, no structured copy.
    // A save written by an earlier version still deserializes.
    let json = serde_json::json!({
        "minute": 7,
        "event_id": { "slot": 1, "generation": 0 },
        "text": "GOAL!",
        "importance": "Critical"
    });
    let e: ds_narrative::NarrativeEntry = serde_json::from_value(json).expect("old save");
    assert_eq!(e.minute, 7);
    assert_eq!(e.text, "GOAL!");
}
