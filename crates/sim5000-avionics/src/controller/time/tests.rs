// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

fn typed(digits: &[u8]) -> TimeEntry {
    let start = TimeEntry::Present;
    (digits.iter()).fold(start, |entry, digit| entry.with(*digit))
}

/// [3: SYS-333]
#[test]
fn the_digits_come_in_from_the_right() {
    let entry = typed(&[1, 3, 0]);
    let digits = [0, 0, 0, 1, 3, 0];
    assert_eq!(entry, TimeEntry::Typed { digits, count: 3 });
    assert_eq!(entry.seconds(), Some(90));
    assert_eq!(entry.without_last(), typed(&[1, 3]));
    assert_eq!(TimeEntry::Present.without_last(), typed(&[]).without_last());
    assert_eq!(typed(&[4]).without_last().without_last().seconds(), Some(0));
}

/// [3: SYS-334]
#[test]
fn a_seventh_digit_and_a_time_that_is_none_are_not_taken() {
    let whole = typed(&[9, 9, 5, 9, 5, 9]);
    assert_eq!(whole.seconds(), Some(359_999));
    assert_eq!(whole.with(1), whole);
    // Zeros in front count as digits too.
    let zeros = typed(&[0; 6]);
    assert_eq!(zeros.with(1), zeros);
    assert_eq!(typed(&[6, 0]).seconds(), None);
    assert_eq!(typed(&[6, 0, 0, 0]).seconds(), None);
    assert_eq!(typed(&[1, 0, 0, 0, 0]).seconds(), Some(3_600));
    assert_eq!(TimeEntry::Present.seconds(), None);
}

/// [3: SYS-099, SYS-341]
#[test]
fn the_right_knobs_enter_a_time_from_its_first_digit() {
    let present = TimeEntry::Present;
    // Two minutes and thirty seconds.
    let first = present.turned(Knob::Small, 1, None);
    assert_eq!(first.seconds(), Some(36_000));
    let entry = first
        .turned(Knob::Small, -1, None)
        .turned(Knob::Large, 3, None);
    let entry = entry
        .turned(Knob::Small, 2, None)
        .turned(Knob::Large, 1, None);
    let entry = entry.turned(Knob::Small, 3, None);
    assert_eq!(entry.seconds(), Some(150));
    // The keypad goes on with it, and the knob begins at the last digit of the keypad.
    assert_eq!(entry.with(5), typed(&[2, 3, 0, 5]));
    assert_eq!(
        typed(&[1, 3]).turned(Knob::Small, 1, None).seconds(),
        Some(14)
    );
    let hours = entry
        .turned(Knob::Large, -9, None)
        .turned(Knob::Small, 1, None);
    assert_eq!(hours.seconds(), Some(36_150));
    assert_eq!(
        hours.with(5).seconds(),
        Some(36_150),
        "every place is taken"
    );
}

/// [3: SYS-341, SYS-342]
#[test]
fn the_large_knob_begins_with_the_first_digit_of_the_time_that_is_there() {
    let present = Some([0, 1, 0, 0, 3, 0]);
    let begun = TimeEntry::Present.turned(Knob::Large, -1, present);
    assert_eq!(begun.seconds(), Some(3_630));
    let changed = begun.turned(Knob::Small, 1, present);
    assert_eq!(changed.seconds(), Some(11 * 3_600 + 30));
    // A time without room is not there.
    let none = TimeEntry::Present.turned(Knob::Large, 1, None);
    assert_eq!(none.seconds(), Some(0));
}
