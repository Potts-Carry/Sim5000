// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::ToString;
use std::vec::Vec;

use super::*;

const WORKS: Health = Health {
    air: State::Valid,
    attitude: State::Valid,
    receiver_gives: true,
};
const NO_FIX: Health = Health {
    receiver_gives: false,
    ..WORKS
};

/// The titles after a step from the beginning, the newest first.
fn after(units: [Health; 2]) -> Vec<&'static str> {
    let mut messages = Messages::default();
    messages.step(&units);
    messages.list().map(|told| told.message.title()).collect()
}

fn at(millis: u64) -> Time {
    Time::from_micros(millis.saturating_mul(1_000))
}

#[test]
fn units_that_work_have_no_message() {
    assert_eq!(after([WORKS; 2]), [""; 0]);
}

/// [3: SYS-309, SYS-311]
#[test]
fn an_air_data_unit_that_fails_is_told_and_the_attitude_unit_gets_no_airspeed() {
    let failed = Health {
        air: State::Failed,
        ..WORKS
    };
    assert_eq!(after([failed, WORKS]), ["ADC1 SERVICE", "AHRS1 TAS"]);
    assert_eq!(after([WORKS, failed]), ["ADC2 SERVICE", "AHRS2 TAS"]);
    // One that has not spoken yet, or for a moment, has not failed.
    let silent = Health {
        air: State::NoData,
        ..WORKS
    };
    assert_eq!(after([WORKS, silent]), ["AHRS2 TAS"]);
}

/// [3: SYS-310]
#[test]
fn an_attitude_unit_tells_which_path_to_the_satellites_it_lacks() {
    let mut messages = Messages::default();
    let mut said = |units| {
        messages.step(&units);
        let active = messages.list().filter(|told| told.is_active);
        active
            .map(|told| told.message.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        said([NO_FIX, WORKS]),
        [
            "AHRS1 using backup GPS source.",
            "AHRS2 not receiving backup GPS information."
        ]
    );
    assert_eq!(
        said([NO_FIX; 2]),
        [
            "AHRS1 not receiving any GPS information.",
            "AHRS2 not receiving any GPS information."
        ]
    );
    assert_eq!(said([WORKS; 2]), [""; 0]);
}

#[test]
fn an_attitude_unit_that_does_not_work_lacks_nothing() {
    for attitude in [State::NoData, State::Failed] {
        let gone = Health {
            air: State::NoData,
            attitude,
            receiver_gives: false,
        };
        assert_eq!(after([gone; 2]), [""; 0]);
    }
}

/// [3: SYS-307]
#[test]
fn the_sign_flashes_until_the_crew_looks() {
    let mut messages = Messages::default();
    assert!(!messages.sign(at(0)));
    messages.step(&[NO_FIX, WORKS]);
    let flashes = |messages: &Messages| [0, 499, 500, 999, 1_000].map(|ms| messages.sign(at(ms)));
    assert_eq!(flashes(&messages), [true, true, false, false, true]);
    // It goes on when the trouble is over before anybody has looked.
    messages.step(&[WORKS; 2]);
    assert_eq!(flashes(&messages), [true, true, false, false, true]);
    messages.look();
    assert_eq!(flashes(&messages), [false; 5]);
    // The next step does not bring it back, the next trouble does.
    messages.step(&[WORKS; 2]);
    assert!(!messages.sign(at(0)));
    messages.step(&[NO_FIX, WORKS]);
    assert!(messages.sign(at(0)));
}

/// [3: SYS-308, SYS-312]
#[test]
fn what_is_over_stays_in_the_list_and_is_new_when_it_comes_again() {
    let mut messages = Messages::default();
    let failed = Health {
        air: State::Failed,
        attitude: State::Failed,
        ..WORKS
    };
    let told = |messages: &Messages| {
        let all = messages.list();
        all.map(|one| (one.message.title(), one.is_active, one.is_new))
            .collect::<Vec<_>>()
    };
    messages.step(&[failed, WORKS]);
    messages.step(&[WORKS, failed]);
    assert_eq!(
        told(&messages),
        [("ADC2 SERVICE", true, true), ("ADC1 SERVICE", false, true)]
    );
    assert_eq!(messages.active(), 1);
    messages.look();
    messages.step(&[failed; 2]);
    assert_eq!(
        told(&messages),
        [("ADC1 SERVICE", true, true), ("ADC2 SERVICE", true, false)]
    );
    assert_eq!(messages.active(), 2);
}

#[test]
fn there_is_room_for_all_of_them_at_once() {
    let mut messages = Messages::default();
    let failed = Health {
        air: State::Failed,
        ..WORKS
    };
    for units in [[NO_FIX, WORKS], [WORKS, NO_FIX], [NO_FIX; 2], [failed; 2]] {
        messages.step(&units);
    }
    for message in Message::EACH {
        let count = messages.list().filter(|told| told.message == message);
        assert_eq!(count.count(), 1, "{message:?}");
    }
}
