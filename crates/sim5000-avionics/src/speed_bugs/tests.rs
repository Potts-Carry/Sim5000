// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::Speed::{Approach, Decision, EnRoute, Reference, Rotation, Safety};
use super::*;

const ALL: [Speed; 6] = [Decision, Rotation, Safety, EnRoute, Reference, Approach];

/// Every speed has a value and its bug is on.
fn all_on() -> SpeedBugs {
    let mut bugs = SpeedBugs::default();
    for (speed, knots) in ALL.into_iter().zip([102, 107, 117, 160, 108, 113]) {
        assert!(bugs.set(speed, knots));
        bugs.switch(speed, true);
    }
    bugs
}

fn is_on(bugs: &SpeedBugs) -> [bool; 6] {
    ALL.map(|speed| bugs.is_on(speed))
}

/// Of PFD-033 the dashes and the button are not here.
///
/// [3: PFD-164]
#[test]
fn a_speed_without_a_value_has_no_bug() {
    let mut bugs = SpeedBugs::default();
    for speed in ALL {
        assert_eq!(bugs.value(speed), None);
        bugs.switch(speed, true);
    }
    bugs.switch_all(Phase::Takeoff, true);
    bugs.switch_all(Phase::Landing, true);
    assert_eq!(is_on(&bugs), [false; 6]);
    // Nor does the value alone put it on.
    assert!(bugs.set(Reference, 108));
    assert_eq!(is_on(&bugs), [false; 6]);
    bugs.switch(Reference, true);
    assert!(bugs.set(Reference, 108));
    assert!(bugs.on().eq([(Reference, 108)]));
}

/// Of PFD-034 the pencil is not here.
///
/// [3: PFD-163]
#[test]
fn no_takeoff_speed_is_below_the_one_before_it() {
    let mut bugs = SpeedBugs::default();
    let mut after = |speed, knots| {
        assert!(bugs.set(speed, knots));
        [Decision, Rotation, Safety, EnRoute].map(|speed| bugs.value(speed))
    };
    assert_eq!(after(Safety, 117), [None, None, Some(117), None]);
    let first = [Some(102), Some(102), Some(117), None];
    assert_eq!(after(Decision, 102), first);
    let raised = [Some(120), Some(120), Some(120), None];
    assert_eq!(after(Decision, 120), raised);
    assert_eq!(after(Safety, 90), raised);
    // A lower one before it takes nothing down.
    assert_eq!(
        after(Decision, 100),
        [Some(100), Some(120), Some(120), None]
    );
}

#[test]
fn a_value_that_has_no_room_is_refused() {
    let mut bugs = all_on();
    assert!(!bugs.set(Decision, 1_000));
    assert_eq!(bugs, all_on());
    assert!(bugs.set(Approach, 999));
}

/// [3: PFD-036]
#[test]
fn all_on_and_all_off_act_on_one_part_and_the_defaults_on_both() {
    let mut bugs = all_on();
    bugs.switch_all(Phase::Takeoff, false);
    assert_eq!(is_on(&bugs), [false, false, false, false, true, true]);
    bugs.switch_all(Phase::Landing, false);
    bugs.switch_all(Phase::Takeoff, true);
    assert_eq!(is_on(&bugs), [true, true, true, true, false, false]);
    assert_eq!(bugs.value(Approach), Some(113));
    bugs.restore();
    assert_eq!(bugs, SpeedBugs::NONE);
}

/// [3: PFD-031]
#[test]
fn the_takeoff_bugs_go_above_200_knots() {
    let mut bugs = all_on();
    bugs.step(None);
    bugs.step(Some(200.0));
    assert_eq!(is_on(&bugs), [true; 6]);
    bugs.step(Some(200.1));
    assert_eq!(is_on(&bugs), [false, false, false, false, true, true]);
    bugs.step(Some(150.0));
    assert_eq!(is_on(&bugs), [false, false, false, false, true, true]);
    assert_eq!(bugs.value(Decision), Some(102));
}
