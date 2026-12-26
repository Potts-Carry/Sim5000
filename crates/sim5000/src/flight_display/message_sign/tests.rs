// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::flight::Flight;
use sim5000_avionics::strip::EngineStrip;
use sim5000_avionics::unit::FlightUnit;

use super::*;
use crate::FlightDisplay;
use crate::flight_display::Instrument;
use crate::seen::{of, seen_on, texts};

const NEW: Flight = Flight {
    message_sign: true,
    ..Flight::UNKNOWN
};

/// [3: SYS-281, SYS-313]
#[test]
fn the_sign_stands_in_the_upper_left_corner_while_there_is_one() {
    let seen = seen_on(Instrument::MessageSign, &NEW);
    assert_eq!(texts(&seen, WHITE), [("MSG".to_owned(), NAME)]);
    assert!(WHOLE.right() < 100.0 && WHOLE.bottom() < 100.0);
    assert_eq!(seen_on(Instrument::MessageSign, &Flight::UNKNOWN), []);
}

/// [3: SYS-313]
#[test]
fn in_reversion_it_stands_in_the_corner_of_the_instruments() {
    let mut unit = FlightUnit::START;
    unit.step(&NEW);
    let strip = EngineStrip::unknown(sim5000_avionics::dial::Dial {
        scale: &[[0.0, -120.0], [1_000.0, 120.0]],
        limits: None,
    });
    let mut display = FlightDisplay::new().unwrap();
    let picture = display.in_reversion(&unit, &strip).unwrap();
    let white = texts(&of(&picture.frame), WHITE);
    let sign = white.iter().find(|(text, _)| text == "MSG").unwrap().1;
    // The part of the instruments begins at 39 % of the width.
    let [x, y] = NAME;
    assert!((sign[0] - 748.8 - x).abs() < 0.01 && (sign[1] - y).abs() < 0.01);
}
