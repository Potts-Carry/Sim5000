// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use super::*;

/// [3: MAP-011]
#[test]
fn there_are_28_from_250_feet_to_1000_miles_and_each_is_further() {
    let feet = |range| match range {
        Range::Feet(feet) => f32::from(feet),
        Range::Miles(miles) => miles * 6_076.1,
    };
    let all: Vec<_> = Range::all().collect();
    assert_eq!(all.len(), 28);
    assert_eq!(all.first(), Some(&Range::Feet(250)));
    assert_eq!(all.last(), Some(&Range::Miles(1000.0)));
    assert!(all.is_sorted_by(|one, next| feet(*one) < feet(*next)));
    assert!(all.contains(&Range::START));
}

/// [3: MAP-012]
#[test]
fn a_click_goes_to_the_next_and_the_ends_hold() {
    let all: Vec<_> = Range::all().collect();
    for pair in all.windows(2) {
        assert_eq!(pair[0].turned(1), pair[1]);
        assert_eq!(pair[1].turned(-1), pair[0]);
        assert_eq!(pair[0].turned(0), pair[0]);
    }
    assert_eq!(Range::START.turned(3), Range::Miles(50.0));
    assert_eq!(Range::START.turned(-3), Range::Miles(5.0));
    assert_eq!(Range::START.turned(i8::MAX), Range::Miles(1000.0));
    assert_eq!(Range::START.turned(i8::MIN), Range::Feet(250));
}
