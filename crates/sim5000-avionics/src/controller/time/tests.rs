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
