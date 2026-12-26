// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::crew::Side;
use sim5000_avionics::units::{Kind, Notice};

use super::*;
use crate::flight_display::Instrument;
use crate::seen::{seen_on, texts};

fn said(notices: [Option<Notice>; 3]) -> Vec<(String, [f32; 2])> {
    let flight = Flight {
        notices,
        ..Flight::UNKNOWN
    };
    texts(&seen_on(Instrument::Notices, &flight), AMBER)
}

/// [3: PFD-160]
#[test]
fn a_unit_of_the_other_side_is_named_in_amber_at_the_upper_left_of_the_attitude() {
    let seen = said([
        Some(Notice::Both(Kind::Attitude, Side::Right)),
        Some(Notice::Both(Kind::Air, Side::Right)),
        None,
    ]);
    let wanted = [
        ("BOTH ON AHRS2".to_owned(), [611.0, 105.0]),
        ("BOTH ON ADC2".to_owned(), [611.0, 135.0]),
    ];
    assert_eq!(seen, wanted);
}

#[test]
fn the_lines_have_no_gap_and_nothing_is_said_of_the_usual_units() {
    let seen = said([None, None, Some(Notice::Using(Kind::Receiver, Side::Left))]);
    assert_eq!(seen, [("USING GPS1".to_owned(), [611.0, 105.0])]);
    assert_eq!(said([None; 3]), []);
}
