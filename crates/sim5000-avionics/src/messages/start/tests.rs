// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const WORKS: Health = Health {
    air: State::Valid,
    attitude: State::Valid,
    receiver_gives: true,
};
const NO_AIR: Health = Health {
    air: State::NoData,
    ..WORKS
};
const NO_ATTITUDE: Health = Health {
    attitude: State::NoData,
    ..WORKS
};
const NO_FIX: Health = Health {
    receiver_gives: false,
    ..WORKS
};

fn at(seconds: u64) -> Time {
    Time::from_micros(seconds.saturating_mul(1_000_000))
}

#[test]
fn units_that_all_speak_end_the_start_at_once() {
    assert!(Start::default().is_over(at(7), &[WORKS; 2]));
    let failed = Health {
        air: State::Failed,
        attitude: State::Failed,
        ..WORKS
    };
    assert!(Start::default().is_over(at(7), &[WORKS, failed]));
}

#[test]
fn a_unit_that_is_only_late_ends_it_when_it_speaks() {
    for late in [NO_AIR, NO_ATTITUDE, NO_FIX] {
        for units in [[late, WORKS], [WORKS, late]] {
            let mut start = Start::default();
            assert!(!start.is_over(at(100), &units));
            assert!(!start.is_over(at(159), &units));
            assert!(start.is_over(at(159), &[WORKS; 2]));
            // What fails later is no start any more.
            assert!(start.is_over(at(160), &units));
        }
    }
}

#[test]
fn a_unit_that_is_dead_from_the_start_is_not_waited_for_any_longer() {
    for dead in [NO_AIR, NO_ATTITUDE, NO_FIX] {
        for units in [[dead, WORKS], [WORKS, dead]] {
            let mut start = Start::default();
            assert!(!start.is_over(at(100), &units));
            assert!(!start.is_over(at(159), &units));
            assert!(start.is_over(at(160), &units));
        }
    }
}
