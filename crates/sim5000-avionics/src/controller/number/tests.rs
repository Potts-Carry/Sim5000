// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

use super::*;

fn typed(digits: &[u8]) -> NumberEntry {
    let start = NumberEntry::Present;
    (digits.iter()).fold(start, |entry, digit| entry.with(*digit, 3))
}

/// [3: SYS-336]
#[test]
fn the_first_digit_takes_the_place_of_the_number_and_the_others_follow() {
    assert_eq!(NumberEntry::Present.number(), None);
    assert_eq!(typed(&[1, 0, 2]).number(), Some(102));
    assert_eq!(typed(&[0]).number(), Some(0));
    assert_eq!(typed(&[0, 7]).number(), Some(7));
    // One that has no room changes nothing.
    assert_eq!(typed(&[1, 0, 2, 5]), typed(&[1, 0, 2]));
}

/// [3: SYS-336]
#[test]
fn the_last_digit_can_be_taken_back_until_none_is_left() {
    let entry = typed(&[4, 0]).without_last();
    assert_eq!(entry.number(), Some(4));
    let empty = NumberEntry::Typed(None);
    assert_eq!(entry.without_last(), empty);
    assert_eq!(empty.without_last(), empty);
    assert_eq!(NumberEntry::Present.without_last(), empty);
    assert_eq!(empty.with(6, 3).number(), Some(6));
}

/// [3: SYS-099, SYS-341]
#[test]
fn the_right_knobs_enter_a_number_from_its_first_digit() {
    let present = NumberEntry::Present;
    let one = present.turned(Knob::Small, 3, 3, None);
    assert_eq!(one.number(), Some(2));
    let blank = one.turned(Knob::Large, 1, 3, None);
    assert_eq!(
        blank.number(),
        Some(2),
        "nothing stands in the next place yet"
    );
    let whole = blank.turned(Knob::Small, 1, 3, None);
    let whole = whole
        .turned(Knob::Large, 1, 3, None)
        .turned(Knob::Small, -1, 3, None);
    assert_eq!(whole.number(), Some(209));
    // There is no fourth place, and an earlier digit can be changed.
    let last = whole
        .turned(Knob::Large, 1, 3, None)
        .turned(Knob::Small, -1, 3, None);
    assert_eq!(last.number(), Some(208));
    let first = last
        .turned(Knob::Large, -2, 3, None)
        .turned(Knob::Small, -1, 3, None);
    assert_eq!(first.number(), Some(108));
}

/// [3: SYS-341]
#[test]
fn the_keypad_and_the_right_knobs_enter_the_same_number() {
    let turned = typed(&[1, 0, 2]).turned(Knob::Small, 1, 3, None);
    assert_eq!(turned.number(), Some(103));
    assert_eq!(turned.without_last(), typed(&[1, 0]));
    assert_eq!(turned.without_last().with(7, 3), typed(&[1, 0, 7]));
    let taken_back = NumberEntry::Typed(None);
    let anew = taken_back.turned(Knob::Large, 1, 3, None);
    assert_eq!(anew.number(), None);
    assert_eq!(anew.turned(Knob::Small, 1, 3, None).number(), Some(0));
}

/// [3: SYS-341, SYS-342]
#[test]
fn the_large_knob_begins_with_the_first_digit_of_the_number_that_is_there() {
    let present = |clicks| NumberEntry::Present.turned(Knob::Large, clicks, 3, Some(102));
    for (clicks, expected) in [(1, 202), (-1, 202), (2, 112), (3, 103), (9, 103)] {
        let begun = present(clicks);
        assert_eq!(begun.number(), Some(102));
        let changed = begun.turned(Knob::Small, 1, 3, Some(102));
        assert_eq!(changed.number(), Some(expected), "{clicks}");
    }
    let none = NumberEntry::Present.turned(Knob::Large, 1, 3, None);
    assert_eq!(none.number(), None);
}
