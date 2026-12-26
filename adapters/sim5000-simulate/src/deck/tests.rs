// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Heading, Message, UnitKind};
use avionics_base::time::Time;

use super::*;

/// What a compass on one side says at `now` that works and has no heading.
fn compass(now: Time, number: u8) -> Sources {
    let heading = Message::measured(now, UnitKind::Attitude, number, Heading::default());
    Sources {
        has_power: true,
        attitude: None,
        heading: Some(heading),
        air: None,
        track: None,
        variation: None,
        utc: None,
    }
}

/// A step at `millis` that finds such a compass on both sides.
fn at(millis: u64) -> Sensed {
    let now = Time::from_micros(millis * 1_000);
    Sensed {
        now,
        left: compass(now, 1),
        right: compass(now, 2),
    }
}

/// The same without power on the left.
fn dead(millis: u64) -> Sensed {
    let mut sensed = at(millis);
    sensed.left.has_power = false;
    sensed
}

fn steps(deck: &Deck) -> Option<u64> {
    deck.unit(Display::LeftFlight).map(|running| running.steps)
}

#[test]
fn a_unit_counts_the_steps_it_has_taken() {
    let mut deck = Deck::default();
    assert_eq!(steps(&deck), None, "nothing runs before the first step");
    deck.go_on(&at(20)).unwrap();
    deck.go_on(&at(40)).unwrap();
    assert_eq!(steps(&deck), Some(2));
    let running = deck.unit(Display::LeftFlight).unwrap();
    assert_eq!(running.unit.flight(), &flight(at(40).now, &at(40).left));
}

#[test]
fn a_step_that_does_not_follow_changes_nothing() {
    let mut deck = Deck::default();
    deck.go_on(&at(40)).unwrap();
    let before = deck.clone();
    for millis in [40, 20] {
        assert!(deck.go_on(&dead(millis)).is_err());
        assert_eq!(deck, before);
    }
}

#[test]
fn a_unit_without_power_is_not_there_and_begins_anew() {
    let mut deck = Deck::default();
    deck.go_on(&at(20)).unwrap();
    deck.go_on(&dead(40)).unwrap();
    assert_eq!(steps(&deck), None);
    deck.go_on(&at(60)).unwrap();
    assert_eq!(steps(&deck), Some(2), "no count comes twice");
    let mut fresh = FlightUnit::START;
    fresh.step(&flight(at(60).now, &at(60).left));
    assert_eq!(deck.unit(Display::LeftFlight).unwrap().unit, &fresh);
}

#[test]
fn a_display_without_power_leaves_the_other_running() {
    let mut deck = Deck::default();
    deck.go_on(&at(20)).unwrap();
    deck.go_on(&dead(40)).unwrap();
    assert_eq!(steps(&deck), None);
    assert_eq!(deck.unit(Display::RightFlight).unwrap().steps, 2);
}

#[test]
fn the_multi_function_display_is_not_there_yet() {
    let mut deck = Deck::default();
    deck.go_on(&at(20)).unwrap();
    assert_eq!(deck.unit(Display::MultiFunction), None);
}
