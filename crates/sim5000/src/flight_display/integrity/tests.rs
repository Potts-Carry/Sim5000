// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::time::Time;
use sim_glass::Rgba8;
use sim5000_avionics::unit::FlightUnit;

use super::*;
use crate::FlightDisplay;
use crate::flight_display::Instrument;
use crate::seen::{Seen, areas, on, texts};

/// The plate after the position was good or not in each of these seconds in turn.
fn after(seconds: &[bool]) -> Vec<Seen> {
    let mut unit = FlightUnit::START;
    for (second, is_good) in (0..).zip(seconds) {
        unit.hear_position(Time::from_micros(second * 1_000_000), *is_good);
    }
    let frame = FlightDisplay::new().unwrap().picture(&unit).unwrap().frame;
    on(Instrument::Integrity, &frame)
}

/// The words of this colour, and the room that they and the areas of `ground` take: all of it is left of the
/// compass, whose marks begin at 718.8 at the height of its middle, 862.5.
fn plate(seen: &[Seen], ink: Rgba8, ground: Rgba8) -> String {
    let areas = areas(seen, ground);
    let corners = areas.iter().flatten();
    for &[x, y] in corners {
        assert!((606.0..726.0).contains(&x) && (764.0..870.0).contains(&y));
        assert!(x < 718.8 || y < 855.0, "{x} {y}");
    }
    assert_eq!(areas.len(), 1);
    let words = texts(seen, ink).into_iter().map(|(text, _)| text);
    words.collect::<Vec<_>>().join("|")
}

/// [3: PFD-148]
#[test]
fn a_position_that_is_missing_stands_in_black_on_amber_left_of_the_compass() {
    for seconds in [&[][..], &[false], &[true, false]] {
        assert_eq!(plate(&after(seconds), BLACK, AMBER), "GPS LOI");
    }
    assert_eq!(after(&[true]), []);
}

/// [3: PFD-167]
#[test]
fn a_position_that_is_good_again_stands_in_white_there() {
    let seen = after(&[true, false, true]);
    assert_eq!(plate(&seen, WHITE, BOX), "GPS|INTEG|OK");
    assert_eq!(
        after(&[true, false, true, true, true, true, true, true]),
        []
    );
}
