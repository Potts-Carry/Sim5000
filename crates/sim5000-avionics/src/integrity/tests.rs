// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// What is said at each of these milliseconds, when the position is good or not.
fn said<const N: usize>(steps: [(u64, bool); N]) -> [Option<Integrity>; N] {
    let mut watch = Watch::Never;
    steps.map(|(millis, is_good)| {
        let now = Time::from_micros(0).after(Duration::from_millis(millis));
        watch.step(now, is_good);
        watch.shown()
    })
}

const LOST: Option<Integrity> = Some(Integrity::Lost);
const RESTORED: Option<Integrity> = Some(Integrity::Restored);

/// [3: PFD-167]
#[test]
fn a_position_that_is_good_again_is_said_for_five_seconds() {
    let steps = [
        (0, true),
        (1_000, false),
        (2_000, true),
        (6_980, true),
        (7_000, true),
        (9_000, true),
    ];
    assert_eq!(said(steps), [None, LOST, RESTORED, RESTORED, None, None]);
    // One that is lost again meanwhile is lost at once, and the five seconds begin anew.
    let steps = [
        (0, true),
        (1_000, false),
        (2_000, true),
        (4_000, false),
        (5_000, true),
        (9_980, true),
        (10_000, true),
    ];
    let again = [None, LOST, RESTORED, LOST, RESTORED, RESTORED, None];
    assert_eq!(said(steps), again);
}

#[test]
fn the_first_position_after_the_power_came_is_not_called_restored() {
    assert_eq!(Watch::Never.shown(), LOST);
    assert_eq!(
        said([(0, false), (20, true), (40, true)]),
        [LOST, None, None]
    );
}
