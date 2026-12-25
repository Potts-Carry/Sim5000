// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::reading::Reading;

fn step(unit: &mut FlightUnit, mach: Reading<f64>) -> Option<f64> {
    unit.step(&Flight {
        mach,
        ..Flight::UNKNOWN
    });
    unit.shown_mach()
}

fn is(mach: f64) -> Reading<f64> {
    Reading::measured(mach, 0.0..=1.0)
}

#[test]
fn a_number_that_is_missing_for_a_while_does_not_take_the_mach_number_away_for_longer() {
    let mut unit = FlightUnit::START;
    assert_eq!(step(&mut unit, is(0.5)), Some(0.5));
    assert_eq!(step(&mut unit, Reading::NO_DATA), None);
    assert_eq!(step(&mut unit, is(0.42)), Some(0.42));
    // Nor does it bring one.
    assert_eq!(step(&mut unit, is(0.39)), None);
    assert_eq!(step(&mut unit, Reading::FAILED), None);
    assert_eq!(step(&mut unit, is(0.42)), None);
}

#[test]
fn a_flight_that_is_taken_back_repeats_itself() {
    let mut unit = FlightUnit::START;
    step(&mut unit, is(0.6));
    let kept = unit;
    let first = [0.42, 0.39, 0.42].map(|mach| step(&mut unit, is(mach)));
    unit = kept;
    let again = [0.42, 0.39, 0.42].map(|mach| step(&mut unit, is(mach)));
    assert_eq!(first, again);
    assert_eq!(first, [Some(0.42), None, None]);
}
