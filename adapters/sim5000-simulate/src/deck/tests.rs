// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Heading, Message, UnitKind};
use avionics_base::time::Time;

use super::*;

/// A step at `millis` that finds a compass which works and has no heading.
fn at(millis: u64) -> Sensed {
    let now = Time::from_micros(millis * 1_000);
    let heading = Message::measured(now, UnitKind::Attitude, 1, Heading::default());
    Sensed {
        now,
        left_has_power: true,
        attitude: None,
        heading: Some(heading),
        air: None,
        track: None,
        variation: None,
        utc: None,
    }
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
    assert_eq!(running.unit.flight(), &flight(&at(40)));
}

#[test]
fn a_step_that_does_not_follow_changes_nothing() {
    let mut deck = Deck::default();
    deck.go_on(&at(40)).unwrap();
    let before = deck.clone();
    for millis in [40, 20] {
        let late = Sensed {
            left_has_power: false,
            ..at(millis)
        };
        assert!(deck.go_on(&late).is_err());
        assert_eq!(deck, before);
    }
}

#[test]
fn a_unit_without_power_is_not_there_and_begins_anew() {
    let mut deck = Deck::default();
    deck.go_on(&at(20)).unwrap();
    let dead = Sensed {
        left_has_power: false,
        ..at(40)
    };
    deck.go_on(&dead).unwrap();
    assert_eq!(steps(&deck), None);
    deck.go_on(&at(60)).unwrap();
    assert_eq!(steps(&deck), Some(2), "no count comes twice");
    let mut fresh = FlightUnit::START;
    fresh.step(&flight(&at(60)));
    assert_eq!(deck.unit(Display::LeftFlight).unwrap().unit, &fresh);
}

#[test]
fn the_other_units_are_not_there_yet() {
    let mut deck = Deck::default();
    deck.go_on(&at(20)).unwrap();
    assert_eq!(deck.unit(Display::MultiFunction), None);
    assert_eq!(deck.unit(Display::RightFlight), None);
}
