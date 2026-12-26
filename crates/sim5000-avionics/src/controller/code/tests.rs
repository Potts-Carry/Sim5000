// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const NOW: Time = Time::START;

fn typed(digits: &[u8]) -> CodeEntry {
    let start = CodeEntry::Present;
    (digits.iter()).fold(start, |entry, digit| entry.with(*digit, NOW))
}

fn shown(entry: CodeEntry) -> [Option<u8>; DIGITS] {
    entry.typed()
}

/// [3: SYS-330]
#[test]
fn the_first_digit_takes_the_place_of_what_was_there() {
    for before in [CodeEntry::Present, CodeEntry::Visual] {
        let entry = before.with(7, NOW);
        assert_eq!(shown(entry), [Some(7), None, None, None]);
        assert_eq!(entry.code(), None);
        assert_eq!(shown(before.without_last()), [None; DIGITS]);
        assert_ne!(before.without_last(), before);
    }
}

/// [3: SYS-330]
#[test]
fn a_fifth_digit_changes_nothing_and_the_last_can_be_taken_back() {
    let whole = typed(&[0, 0, 4, 2]);
    assert_eq!(whole.code(), Code::new(0o0042));
    assert_eq!(whole.with(5, NOW.after(Duration::from_secs(1))), whole);
    let less = whole.without_last();
    assert_eq!((shown(less), less.code()), (shown(typed(&[0, 0, 4])), None));
    assert_eq!(less.with(3, NOW).code(), Code::new(0o0043));
    assert_eq!(typed(&[]).without_last().without_last().code(), None);
}
