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

/// [3: SYS-099, SYS-341]
#[test]
fn a_code_of_the_right_knobs_waits_for_enter() {
    let later = NOW.after(Duration::from_secs(60));
    for before in [CodeEntry::Present, CodeEntry::Visual] {
        let mut entry = before.turned(Knob::Small, 1, None);
        for clicks in [2, 3, -1] {
            assert_eq!(entry.code(), None);
            entry = entry
                .turned(Knob::Large, 1, None)
                .turned(Knob::Small, clicks, None);
        }
        assert_eq!(entry.code(), Code::new(0o0127));
        assert!(!entry.counts_at(later));
    }
}

/// [3: SYS-335, SYS-341]
#[test]
fn a_typed_code_that_a_knob_touches_no_longer_counts_by_itself() {
    let whole = typed(&[4, 5, 2, 1]);
    assert!(whole.counts_at(NOW.after(COUNTS_AFTER)));
    for (knob, code) in [(Knob::Large, 0o4521), (Knob::Small, 0o4522)] {
        let turned = whole.turned(knob, 1, None);
        assert_eq!(turned.code(), Code::new(code));
        assert!(!turned.counts_at(NOW.after(COUNTS_AFTER)));
    }
    // The knob goes on where the next digit was to come.
    let begun = typed(&[4, 5]).turned(Knob::Small, 2, None);
    assert_eq!(shown(begun), [Some(4), Some(5), Some(1), None]);
    assert_eq!(
        shown(begun.with(6, NOW)),
        [Some(4), Some(5), Some(1), Some(6)]
    );
}

/// [3: SYS-342]
#[test]
fn the_large_knob_begins_with_the_first_digit_of_the_code_that_is_there() {
    let present = Code::new(0o4521);
    for clicks in [1, -1] {
        let begun = CodeEntry::Present.turned(Knob::Large, clicks, present);
        assert_eq!(begun.code(), present);
        let changed = begun.turned(Knob::Small, 1, present);
        assert_eq!(changed.code(), Code::new(0o5521));
        let next = changed.turned(Knob::Large, 1, present);
        let next = next.turned(Knob::Small, -1, present);
        assert_eq!(next.code(), Code::new(0o5421));
    }
    // The code for flight under visual rules is what the crew sees after its button.
    let visual = CodeEntry::Visual.turned(Knob::Large, 1, present);
    assert_eq!(visual.code(), Some(Code::VISUAL));
}
