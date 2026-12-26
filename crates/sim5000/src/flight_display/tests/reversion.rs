// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::dial::Dial;

use super::*;
use crate::seen::texts;

const TURBINE: Dial = Dial {
    scale: &[[0.0, -120.0], [1_000.0, 120.0]],
    limits: None,
};

fn level() -> FlightUnit {
    let mut unit = FlightUnit::START;
    unit.step(&Flight {
        pitch_deg: is(2.0),
        bank_deg: is(10.0),
        airspeed_kt: is(250.0),
        altitude_ft: is(12_000.0),
        heading_deg: is(90.0),
        true_airspeed_kt: is(301.0),
        ..Flight::UNKNOWN
    });
    unit
}

/// [3: SYS-187, PFD-161]
#[test]
fn the_instruments_keep_their_size_and_move_to_the_right_together() {
    let mut display = FlightDisplay::new().unwrap();
    let full = display.picture(&level()).unwrap();
    let strip = EngineStrip::unknown(TURBINE);
    let mut picture = display.in_reversion(&level(), &strip).unwrap();
    assert_eq!(picture.failed, []);
    // The strip and the black part come last, so they cover what reaches beyond the instruments.
    picture.frame.sheets[0].scenes.pop();
    let white = |picture: &Picture| texts(&of(&picture.frame), crate::colours::WHITE);
    let (before, after) = (white(&full), white(&picture));
    assert!(before.len() > 20);
    assert_eq!(before.len(), after.len());
    for ((text, from), (same, to)) in before.iter().zip(&after) {
        assert_eq!(text, same);
        assert!((to[0] - from[0] - ASIDE).abs() < 0.01 && (to[1] - from[1]).abs() < 0.01);
        // Nothing with letters is covered or leaves the screen.
        assert!((LEFT_PART.w..SCREEN.w).contains(&to[0]), "{text} {to:?}");
    }
    // The middle of the attitude: 702 of 1045 parts of the figure.
    let share = (960.0 + ASIDE) / SCREEN.w;
    assert!((share - 702.0 / 1_045.0).abs() < 0.002, "{share}");
}

#[test]
fn engine_indications_that_cannot_be_drawn_are_crossed_out_and_the_instruments_stay() {
    let mut display = FlightDisplay::new().unwrap();
    let strip = EngineStrip::unknown(TURBINE);
    let whole = display.in_reversion(&level(), &strip).unwrap();
    let mut bare = whole.clone();
    bare.frame.sheets[0].scenes.pop();
    let lost = display.beside(bare, |canvas| {
        // More letters than a scene can hold in one text.
        let style = Text::new(FaceId::Flight, 20.0, RED);
        canvas.text(pt(0.0, 0.0), style, &"0".repeat(100_000));
    });
    let lost = lost.unwrap();
    assert!(lost.failed_engines.is_some());
    let [mut before, mut after] = [whole, lost].map(|one| one.frame.sheets[0].scenes.clone());
    assert_ne!(before.pop(), after.pop());
    assert_eq!(before, after);
}
