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
