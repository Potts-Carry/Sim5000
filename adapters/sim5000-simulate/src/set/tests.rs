// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::time::STEP;
use sim_avionics_bay::AirData;
use sim_core::AirframeArticulation;

use super::*;
use crate::flight::tests::{AIR, LIES, fly as step_at, measured, sim};
use crate::sensed::{Desk, Machinery, Sources, step_in};

/// Takes `steps` steps of a level flight in which the pressure falls and the fan of the engine speeds up.
pub(crate) fn fly(set: &mut Set, steps: u32) {
    for _ in 0..steps {
        let millis = set.now.after(STEP).micros() / 1_000;
        let seconds = set.now.since(Time::START).unwrap().as_secs_f64();
        let static_pa = 90_000.0 - 0.1 * seconds;
        let air = AirData {
            static_pa: Some(static_pa),
            ..AIR
        };
        let mut airframe = AirframeArticulation::default();
        airframe.gauges.engine_count = 1;
        airframe.gauges.engines[0].n1_pct = 50.0 + 10.0 * seconds;
        let sides = [measured(millis, Some(LIES), Some(air)); 2];
        step_in(set, sim(millis), sides, &[], &airframe);
    }
}

/// A step at which all displays are without power.
pub(crate) fn lose_power(set: &mut Set) {
    let dead = Sources {
        has_power: false,
        attitude: None,
        heading: None,
        air: None,
        position: None,
        track: None,
        variation: None,
        utc: None,
    };
    let now = set.now.after(STEP);
    set.begin(now);
    set.go_on(&Sensed {
        now,
        left: dead,
        right: dead,
        centre: Machinery {
            has_power: false,
            engines: [None; 2],
            tanks: [None; 5],
        },
        on_ground: None,
        desk: Desk {
            have_power: [false; 2],
            transponder: None,
        },
    });
}

fn events(set: &Set) -> u64 {
    let events = set.shared.events.take();
    let last = events.last().get();
    set.shared.events.set(events);
    last
}

#[test]
fn a_set_goes_by_the_clock_of_the_simulator() {
    let mut set = Set::switched_on(&[], [None; 5]);
    for millis in [3_600_000, 3_600_020] {
        step_at(&mut set, millis, Some(LIES), Some(AIR));
        assert_eq!(set.now, Time::from_micros(millis * 1_000));
    }
    assert_eq!(set.flight_display(Side::Left).unwrap().steps, 2);
    assert_eq!(events(&set), 0);
}

#[test]
fn a_copy_goes_on_exactly_as_the_set_does() {
    let mut set = Set::switched_on(&[], [None; 5]);
    fly(&mut set, 3);
    let mut copy = set.clone();
    fly(&mut set, 2);
    fly(&mut copy, 2);
    let units = [&set, &copy].map(|set| set.flight_display(Side::Left));
    assert_eq!(units[0], units[1]);
    assert_eq!(set.now, copy.now);
}

#[test]
fn a_flight_that_is_taken_back_is_heard_of_once() {
    let mut set = Set::switched_on(&[], [None; 5]);
    fly(&mut set, 3);
    let kept = set.clone();
    fly(&mut set, 1);
    assert_eq!(events(&set), 0, "a copy alone is no rewind");
    for times in 1..=2 {
        let mut back = kept.clone();
        fly(&mut back, 5);
        assert_eq!(events(&back), times);
        assert_ne!(back.deck, set.deck);
    }
}

mod controls;
mod messages;
