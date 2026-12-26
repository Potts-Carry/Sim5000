// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{AirData, Heading, Message, Range, Reading, UnitKind};
use avionics_base::time::Time;
use sim5000_avionics::flight::AltitudeLook;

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
    deck.go_on(&at(20), &[]).unwrap();
    deck.go_on(&at(40), &[]).unwrap();
    assert_eq!(steps(&deck), Some(2));
    let running = deck.unit(Display::LeftFlight).unwrap();
    assert_eq!(
        running.unit.flight(),
        &flight(at(40).now, &at(40).left, &Crew::default())
    );
}

#[test]
fn a_step_that_does_not_follow_changes_nothing() {
    let mut deck = Deck::default();
    deck.go_on(&at(40), &[]).unwrap();
    let before = deck.clone();
    for millis in [40, 20] {
        assert!(deck.go_on(&dead(millis), &[]).is_err());
        assert_eq!(deck, before);
    }
}

#[test]
fn a_unit_without_power_is_not_there_and_begins_anew() {
    let mut deck = Deck::default();
    deck.go_on(&at(20), &[]).unwrap();
    deck.go_on(&dead(40), &[]).unwrap();
    assert_eq!(steps(&deck), None);
    deck.go_on(&at(60), &[]).unwrap();
    assert_eq!(steps(&deck), Some(2), "no count comes twice");
    let mut fresh = FlightUnit::START;
    fresh.step(&flight(at(60).now, &at(60).left, &Crew::default()));
    assert_eq!(deck.unit(Display::LeftFlight).unwrap().unit, &fresh);
}

#[test]
fn a_display_without_power_leaves_the_other_running() {
    let mut deck = Deck::default();
    deck.go_on(&at(20), &[]).unwrap();
    deck.go_on(&dead(40), &[]).unwrap();
    assert_eq!(steps(&deck), None);
    assert_eq!(deck.unit(Display::RightFlight).unwrap().steps, 2);
}

#[test]
fn the_multi_function_display_is_not_there_yet() {
    let mut deck = Deck::default();
    deck.go_on(&at(20), &[]).unwrap();
    assert_eq!(deck.unit(Display::MultiFunction), None);
}

/// What both displays show as the selected heading, where they have power.
fn selected(deck: &Deck) -> [Option<u16>; 2] {
    [Display::LeftFlight, Display::RightFlight].map(|one| {
        let running = deck.unit(one)?;
        running.unit.flight().selected_heading_deg
    })
}

/// A step at `millis` with these headings on the left and on the right.
fn headed(millis: u64, headings: [Option<f64>; 2]) -> Sensed {
    let mut sensed = at(millis);
    let round = Range::new(0.0, 360.0).unwrap();
    let [left, right] = headings.map(|heading| Heading {
        magnetic: heading.map_or(Reading::no_data(), |heading| {
            Reading::measured(heading, round)
        }),
        ..Heading::default()
    });
    let said = |number, heading| {
        Some(Message::measured(
            sensed.now,
            UnitKind::Attitude,
            number,
            heading,
        ))
    };
    (sensed.left.heading, sensed.right.heading) = (said(1, left), said(2, right));
    sensed
}

/// [3: PFD-067]
#[test]
fn one_knob_sets_the_selected_heading_of_both_displays() {
    let mut deck = Deck::default();
    let mut after = |sensed: Sensed, acts: &[Act]| {
        deck.go_on(&sensed, acts).unwrap();
        selected(&deck)
    };
    assert_eq!(after(at(20), &[]), [Some(360); 2]);
    let clicks = [Act::TurnHeading(3), Act::TurnHeading(-1)];
    assert_eq!(after(at(40), &clicks), [Some(2); 2]);
    assert_eq!(after(at(60), &[]), [Some(2); 2]);
    // A push takes the present heading, and a click after it counts from there.
    let both = [Some(123.4), Some(124.6)];
    assert_eq!(after(headed(80, both), &[Act::TakeHeading]), [Some(123); 2]);
    let clicks = [Act::TakeHeading, Act::TurnHeading(1)];
    assert_eq!(after(headed(100, both), &clicks), [Some(124); 2]);
    let right = [None, Some(124.6)];
    assert_eq!(
        after(headed(120, right), &[Act::TakeHeading]),
        [Some(125); 2]
    );
    assert_eq!(
        after(headed(140, [None; 2]), &[Act::TakeHeading]),
        [Some(125); 2]
    );
}

#[test]
fn the_selected_heading_outlasts_one_display_and_not_both() {
    let mut deck = Deck::default();
    deck.go_on(&at(20), &[Act::TurnHeading(90)]).unwrap();
    deck.go_on(&dead(40), &[Act::TurnHeading(1)]).unwrap();
    assert_eq!(selected(&deck), [None, Some(91)]);
    deck.go_on(&at(60), &[]).unwrap();
    assert_eq!(selected(&deck), [Some(91); 2]);
    let mut dark = dead(80);
    dark.right.has_power = false;
    deck.go_on(&dark, &[Act::TurnHeading(5)]).unwrap();
    assert_eq!(selected(&deck), [None; 2]);
    deck.go_on(&at(100), &[]).unwrap();
    assert_eq!(selected(&deck), [Some(360); 2]);
}

#[test]
fn one_knob_sets_the_selected_altitude_of_both_displays_and_the_altitude_of_the_left_counts() {
    let mut deck = Deck::default();
    let flying = |millis: u64, altitudes: [Option<f64>; 2]| {
        let mut sensed = at(millis);
        let range = Range::new(0.0, 50_000.0).unwrap();
        let [left, right] = altitudes.map(|altitude| AirData {
            pressure_altitude: altitude
                .map_or(Reading::no_data(), |feet| Reading::measured(feet, range)),
            ..AirData::default()
        });
        let said = |number, air| {
            Some(Message::measured(
                sensed.now,
                UnitKind::AirData,
                number,
                air,
            ))
        };
        (sensed.left.air, sensed.right.air) = (said(1, left), said(2, right));
        sensed
    };
    let mut after = |sensed: Sensed, acts: &[Act]| {
        deck.go_on(&sensed, acts).unwrap();
        [Display::LeftFlight, Display::RightFlight].map(|one| {
            let selected = deck.unit(one).unwrap().unit.flight().selected_altitude;
            selected.map(|selected| (selected.feet, selected.look))
        })
    };
    assert_eq!(after(flying(20, [Some(8_000.0); 2]), &[]), [None; 2]);
    let up = Act::TurnAltitude {
        clicks: 2,
        held: false,
    };
    let both = [Some(8_000.0), Some(9_100.0)];
    let far = Some((10_000, AltitudeLook::Plain));
    assert_eq!(after(flying(40, both), &[up]), [far; 2]);
    let near = Some((10_000, AltitudeLook::Approaching));
    assert_eq!(after(flying(60, [None, Some(9_100.0)]), &[]), [near; 2]);
}
