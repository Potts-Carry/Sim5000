// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const EMPTY: Places<4> = Places::new([None; 4], 0);
/// Digits up to 7 in a field for three of them.
const FIELD: (u8, usize) = (7, 3);

fn after(turns: &[(Knob, i8)]) -> Places<4> {
    let turned = |places: Places<4>, turn: &(Knob, i8)| places.turned(turn.0, turn.1, FIELD);
    turns.iter().fold(EMPTY, turned)
}

/// [3: SYS-177, SYS-341]
#[test]
fn the_small_knob_goes_round_the_digits_both_ways() {
    let first = |clicks| after(&[(Knob::Small, clicks)]).digits()[0];
    for (clicks, digit) in [(1, 0), (2, 1), (8, 7), (9, 0), (-1, 7), (-8, 0), (-9, 7)] {
        assert_eq!(first(clicks), Some(digit), "{clicks}");
    }
    let back = after(&[(Knob::Small, 1), (Knob::Small, -1)]);
    assert_eq!(back.digits()[0], Some(7));
    assert_eq!(after(&[(Knob::Small, i8::MIN)]).digits()[0], Some(0));
}

/// [3: SYS-178, SYS-341]
#[test]
fn the_large_knob_goes_no_further_than_the_first_empty_place() {
    assert_eq!(after(&[(Knob::Large, 1)]), EMPTY);
    let one = [(Knob::Small, 3), (Knob::Large, 5)];
    assert_eq!(after(&one).at(), 1);
    let two = [one[0], one[1], (Knob::Small, 5), (Knob::Large, 1)];
    assert_eq!(after(&two).digits(), [Some(2), Some(4), None, None]);
    assert_eq!(after(&two).at(), 2);
    // The field ends with its third place.
    let whole = [&two[..], &[(Knob::Small, 1), (Knob::Large, 9)]].concat();
    assert_eq!(after(&whole).at(), 2);
    // An earlier place is changed and the later ones stay.
    let changed = [&whole[..], &[(Knob::Large, -9), (Knob::Small, 1)]].concat();
    assert_eq!(after(&changed).digits(), [Some(3), Some(4), Some(0), None]);
    assert_eq!(after(&changed).at(), 0);
}
