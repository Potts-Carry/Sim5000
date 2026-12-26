// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use super::*;

fn near(value: Option<f64>, wanted: f64) {
    let value = value.unwrap();
    assert!((value - wanted).abs() < 0.5, "{value} is not {wanted}");
}

#[test]
fn the_pointer_stands_where_the_figures_have_it() {
    for (percent, degrees) in [(58.0, -20.0), (78.0, 20.0), (90.0, 58.0), (92.0, 64.5)] {
        near(FAN.degrees(percent), degrees);
    }
    assert_eq!(FAN.degrees(0.0), Some(-120.0));
    assert_eq!(FAN.degrees(110.0), Some(120.0));
}

#[test]
fn beyond_its_ends_the_scale_has_no_place() {
    for value in [-0.1, 110.1, f64::NAN, f64::INFINITY] {
        assert_eq!(FAN.degrees(value), None, "{value}");
    }
}

#[test]
fn a_limit_belongs_to_the_band_that_begins_there() {
    for (value, band) in [
        (12.4, Band::Plain),
        (12.5, Band::Normal),
        (100.2, Band::Normal),
        (100.3, Band::Caution),
        (102.6, Band::Caution),
        (102.7, Band::Warning),
        (200.0, Band::Warning),
    ] {
        assert_eq!(FAN.band(value), band, "{value}");
    }
}

#[test]
fn the_bands_follow_each_other_from_one_end_to_the_other() {
    let bands: Vec<_> = FAN.bands().collect();
    let names: Vec<_> = bands.iter().map(|(band, _)| *band).collect();
    let all = [Band::Plain, Band::Normal, Band::Caution, Band::Warning];
    assert_eq!(names, all);
    // Where the colours begin in the figure.
    for ((_, [from, _]), wanted) in bands.iter().zip([-120.0, -98.5, 90.0, 97.5]) {
        near(Some(*from), wanted);
    }
    for pair in bands.windows(2) {
        assert_eq!(pair[0].1[1], pair[1].1[0]);
    }
    assert_eq!(bands[3].1[1], 120.0);
}

#[test]
fn without_limits_the_scale_is_plain_and_says_nothing_of_any_value() {
    let dial = Dial {
        limits: None,
        ..FAN
    };
    let bands: Vec<_> = dial.bands().collect();
    assert_eq!(bands, [(Band::Plain, [-120.0, 120.0])]);
    assert_eq!(dial.band(105.0), Band::Plain);
}
