// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::map::{Position, Range};
use crate::reading::Reading;

/// [3: SYS-145, SYS-154, MAP-017]
#[test]
fn each_side_begins_with_a_map_of_its_own() {
    let mut panes = Panes::START;
    assert_eq!(panes.full, None);
    panes.map_mut(Side::Right).unwrap().range = Range::Miles(40.0);
    let range = |side| panes.map(side).unwrap().range;
    assert_eq!(Side::ALL.map(range), [Range::START, Range::Miles(40.0)]);
}

/// [3: SYS-157, SYS-158]
#[test]
fn the_one_large_pane_is_that_of_one_side() {
    for (side, other) in [(Side::Left, Side::Right), (Side::Right, Side::Left)] {
        let mut panes = Panes::START;
        panes.map_mut(other).unwrap().range = Range::Miles(40.0);
        panes.full = Some(side);
        assert_eq!(panes.layout(side), Layout::Full);
        assert_eq!(panes.layout(other), Layout::Other);
        assert_eq!(panes.map(other), None);
        assert_eq!(panes.map_mut(other), None);
        assert_eq!(panes.map(side).unwrap().range, Range::START);
        // The other one has its settings and the position when it is there again.
        panes.step(Told {
            has_position: true,
            airspeed_kt: Reading::NO_DATA,
            ..Told::NOTHING
        });
        panes.full = None;
        let map = panes.map(other).unwrap();
        assert_eq!(map.range, Range::Miles(40.0));
        assert_eq!(map.position(), Position::Measured);
    }
}
