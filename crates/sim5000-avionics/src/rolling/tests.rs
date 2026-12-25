// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

fn near<T: PartialEq + core::fmt::Debug>(shown: &[(T, f64)], wanted: &[(T, f64)]) {
    assert_eq!(shown.len(), wanted.len());
    for ((figure, above), (other, place)) in shown.iter().zip(wanted) {
        assert_eq!(figure, other, "{shown:?}");
        assert!((above - place).abs() < 1e-6, "{shown:?}");
    }
}

#[test]
fn the_lowest_wheel_turns_all_the_time_and_greater_values_come_from_above() {
    let ones = |value| lowest(value, 1.0, 10);
    near(&ones(247.0), &[(6, -1.0), (7, 0.0), (8, 1.0), (9, 2.0)]);
    near(
        &ones(249.25),
        &[(8, -1.25), (9, -0.25), (0, 0.75), (1, 1.75)],
    );
    let twenties = |value| lowest(value, 20.0, 5);
    near(
        &twenties(1_550.0),
        &[(1, -1.5), (2, -0.5), (3, 0.5), (4, 1.5)],
    );
}

#[test]
fn below_zero_the_lowest_wheel_counts_the_other_way() {
    let twenties = |value| lowest(value, 20.0, 5);
    near(&twenties(0.0), &[(1, -1.0), (0, 0.0), (1, 1.0), (2, 2.0)]);
    near(
        &twenties(-30.0),
        &[(3, -1.5), (2, -0.5), (1, 0.5), (0, 1.5)],
    );
}

#[test]
fn a_higher_wheel_turns_only_with_the_last_step_of_the_lowest() {
    let some = |[a, b]: [(u8, f64); 2]| [(Some(a.0), a.1), (Some(b.0), b.1)];
    near(&higher(247.9, 10.0, 1.0), &some([(4, 0.0), (5, 1.0)]));
    near(&higher(249.5, 10.0, 1.0), &some([(4, -0.5), (5, 0.5)]));
    near(&higher(250.0, 10.0, 1.0), &some([(5, 0.0), (6, 1.0)]));
    near(&higher(249.5, 100.0, 1.0), &some([(2, 0.0), (3, 1.0)]));
    near(&higher(299.5, 100.0, 1.0), &some([(2, -0.5), (3, 0.5)]));
    near(&higher(9_970.0, 100.0, 20.0), &some([(9, 0.0), (0, 1.0)]));
    near(&higher(9_990.0, 100.0, 20.0), &some([(9, -0.5), (0, 0.5)]));
}

#[test]
fn a_zero_before_the_number_is_left_out_and_one_in_it_stays() {
    near(&higher(99.5, 100.0, 1.0), &[(None, -0.5), (Some(1), 0.5)]);
    near(&higher(45.0, 100.0, 1.0), &[(None, 0.0), (Some(1), 1.0)]);
    near(
        &higher(1_045.0, 100.0, 20.0),
        &[(Some(0), 0.0), (Some(1), 1.0)],
    );
}

#[test]
fn below_zero_a_higher_wheel_turns_the_other_way() {
    near(
        &higher(-190.0, 100.0, 20.0),
        &[(Some(1), 0.5), (Some(2), -0.5)],
    );
}

#[test]
fn a_number_no_counter_has_does_no_harm() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300] {
        assert!(lowest(value, 20.0, 5).iter().all(|(figure, _)| *figure < 5));
        let higher = higher(value, 100.0, 20.0);
        assert!(
            higher
                .iter()
                .all(|(figure, _)| figure.is_none_or(|one| one < 10))
        );
    }
}
