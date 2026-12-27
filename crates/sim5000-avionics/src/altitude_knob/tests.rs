// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// The altitude after each of these turns, from 2000 ft on.
fn after<const N: usize>(minimum: Option<u16>, turns: [(i8, bool); N]) -> [Option<i32>; N] {
    let mut selected = SelectedAltitude::default();
    turn(&mut selected, 1, false, Some(Feet(1_000.0)), None);
    turns.map(|(clicks, held)| {
        turn(&mut selected, clicks, held, None, minimum);
        selected.feet()
    })
}

/// [3: PFD-043, PFD-169]
#[test]
fn the_knob_also_stops_at_the_minimum_altitude() {
    let click = |clicks, held| (clicks, held);
    // Held down it goes by hundreds, and past the minimum it is at whole hundreds again.
    let down = [click(-7, true), click(-1, true), click(-1, true)];
    assert_eq!(after(Some(1_230), down), [1_300, 1_230, 1_200].map(Some));
    let up = [
        click(-8, true),
        click(-1, true),
        click(1, true),
        click(1, true),
    ];
    let stops = [1_230, 1_200, 1_230, 1_300].map(Some);
    assert_eq!(after(Some(1_230), up), stops);
    // The large steps stop there too, one way and the other.
    let large = [click(-1, false), click(-1, false), click(2, false)];
    assert_eq!(after(Some(1_230), large), [1_230, 300, 2_200].map(Some));
}

#[test]
fn a_minimum_that_is_a_whole_hundred_and_none_at_all_change_no_step() {
    let turns = [(-1, false), (-3, true), (2, false), (0, false)];
    let plain = [1_000, 700, 2_700, 2_700].map(Some);
    for minimum in [None, Some(800), Some(1_500), Some(16_000)] {
        assert_eq!(after(minimum, turns), plain);
    }
}
