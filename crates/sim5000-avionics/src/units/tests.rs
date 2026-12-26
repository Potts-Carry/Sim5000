// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::{String, ToString};
use std::vec::Vec;

use super::*;

const BOTH_GIVE: [bool; 2] = [true; 2];

/// What the left and the right display say.
fn said(choice: &Choice, receivers_give: [bool; 2]) -> [Vec<String>; 2] {
    let [left, right] = choice.units(receivers_give);
    let words = |notices: [Option<Notice>; 3]| {
        let notices = notices.into_iter().flatten();
        notices.map(|one| one.to_string()).collect()
    };
    [
        words(notices(Side::Left, left, Some(right))),
        words(notices(Side::Right, right, Some(left))),
    ]
}

#[test]
fn each_display_begins_with_its_own_units_and_says_nothing() {
    let choice = Choice::default();
    let own = [Sides::of(Side::Left), Sides::of(Side::Right)];
    assert_eq!(choice.units(BOTH_GIVE), own);
    assert_eq!(said(&choice, BOTH_GIVE), [[""; 0]; 2]);
}

/// [3: PFD-156, PFD-157]
#[test]
fn a_unit_that_both_displays_take_is_named_on_both() {
    let mut choice = Choice::default();
    choice.take_attitude(Side::Left, Side::Right);
    choice.take_air(Side::Left, Side::Right);
    assert_eq!(
        said(&choice, BOTH_GIVE),
        [["BOTH ON AHRS2", "BOTH ON ADC2"]; 2]
    );
    let mut choice = Choice::default();
    choice.take_air(Side::Right, Side::Left);
    assert_eq!(said(&choice, BOTH_GIVE), [["BOTH ON ADC1"]; 2]);
}

/// [3: PFD-158]
#[test]
fn displays_that_have_changed_places_each_name_their_unit() {
    let mut choice = Choice::default();
    for (side, unit) in [(Side::Left, Side::Right), (Side::Right, Side::Left)] {
        choice.take_attitude(side, unit);
        choice.take_air(side, unit);
    }
    let wanted = [["USING AHRS2", "USING ADC2"], ["USING AHRS1", "USING ADC1"]];
    assert_eq!(said(&choice, BOTH_GIVE), wanted);
}

#[test]
fn a_display_that_is_dark_shares_nothing() {
    let mut choice = Choice::default();
    choice.take_air(Side::Left, Side::Right);
    let [left, _] = choice.units(BOTH_GIVE);
    let said = notices(Side::Left, left, None);
    assert_eq!(
        said,
        [None, Some(Notice::Using(Kind::Air, Side::Right)), None]
    );
}

/// [3: PFD-159]
#[test]
fn both_displays_take_the_only_receiver_that_gives_something() {
    let choice = Choice::default();
    assert_eq!(said(&choice, [false, true]), [["BOTH ON GPS2"]; 2]);
    assert_eq!(said(&choice, [true, false]), [["BOTH ON GPS1"]; 2]);
    assert_eq!(said(&choice, [false, false]), [[""; 0]; 2]);
}

#[test]
fn a_choice_can_be_taken_back() {
    let mut choice = Choice::default();
    choice.take_air(Side::Left, Side::Right);
    choice.take_air(Side::Left, Side::Left);
    assert_eq!(choice, Choice::default());
}
