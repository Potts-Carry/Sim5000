// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

#[test]
fn a_value_that_cannot_be_true_is_a_failure_and_is_not_shown() {
    for reading in [
        Reading::measured(500.1, 0.0..=500.0),
        Reading::measured(-0.1, 0.0..=500.0),
        Reading::measured(f64::NAN, 0.0..=500.0),
        Reading::measured(f64::INFINITY, 0.0..=f64::INFINITY),
        Reading::FAILED,
    ] {
        assert_eq!((reading.state(), reading.valid()), (State::Failed, None));
    }
}

#[test]
fn no_value_is_not_a_failure() {
    let nothing = Reading::<f64>::NO_DATA;
    assert_eq!((nothing.state(), nothing.valid()), (State::NoData, None));
}

#[test]
fn a_value_within_the_range_and_at_its_ends_is_shown_as_it_is() {
    for value in [0.0, 249.5, 500.0] {
        let reading = Reading::measured(value, 0.0..=500.0);
        let shown = (reading.state(), reading.valid());
        assert_eq!(shown, (State::Valid, Some(value)));
    }
}
