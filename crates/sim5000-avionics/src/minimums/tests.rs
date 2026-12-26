// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::Look::{Near, Plain, Reached};
use super::*;

fn baro(feet: u16) -> Minimums {
    let mut minimums = Minimums::default();
    minimums.choose(Source::Baro);
    assert!(minimums.set(feet));
    minimums
}

/// How the minimum of 1000 ft looks at each of these altitudes in turn, in the air.
fn looks<const N: usize>(alert: &mut Alert, altitudes: [f64; N]) -> [Look; N] {
    let minimum = baro(1_000).in_use();
    altitudes.map(|altitude| {
        alert.step(minimum, Some(altitude), Some(false));
        alert.shown().unwrap().1
    })
}

/// Of PFD-116 the page is not here.
#[test]
fn there_is_none_at_first_and_only_0_to_16000_feet_are_taken() {
    let mut minimums = Minimums::default();
    assert_eq!((minimums.source(), minimums.in_use()), (Source::Off, None));
    assert!(minimums.set(16_000));
    assert!(!minimums.set(16_001));
    assert_eq!(minimums.feet(), 16_000);
    assert!(minimums.set(0));
    minimums.choose(Source::Baro);
    assert_eq!(minimums.in_use().map(|minimum| minimum.feet), Some(0));
}

/// [3: PFD-117]
#[test]
fn another_source_leaves_the_altitude_as_it_was() {
    let mut minimums = baro(257);
    minimums.choose(Source::Off);
    assert_eq!((minimums.in_use(), minimums.feet()), (None, 257));
    minimums.choose(Source::Baro);
    assert_eq!(minimums.in_use().map(|minimum| minimum.feet), Some(257));
}

#[test]
fn it_is_near_from_100_feet_above_it_on() {
    let mut alert = Alert::START;
    let looks = looks(&mut alert, [1_150.0, 1_101.0, 1_100.0, 1_001.0, 1_101.0]);
    assert_eq!(looks, [Plain, Plain, Near, Near, Plain]);
}

#[test]
fn it_is_reached_at_its_altitude_and_stays_so_below() {
    let mut alert = Alert::START;
    let looks = looks(&mut alert, [1_200.0, 1_001.0, 1_000.0, 700.0, 1_049.0]);
    assert_eq!(looks, [Plain, Near, Reached, Reached, Reached]);
}

/// [3: PFD-113]
#[test]
fn there_is_no_alert_before_the_aircraft_was_150_feet_above_it_nor_on_the_ground() {
    let mut alert = Alert::START;
    let below = looks(&mut alert, [900.0, 1_050.0, 1_149.0, 1_050.0, 900.0]);
    assert_eq!(below, [Plain; 5]);
    assert_eq!(looks(&mut alert, [1_150.0, 1_050.0]), [Plain, Near]);
    alert.step(baro(1_000).in_use(), Some(1_050.0), Some(true));
    assert_eq!(alert.shown(), Some((1_000, Plain)));
}

/// [3: PFD-114, PFD-162]
#[test]
fn a_climb_to_50_feet_above_it_ends_the_alerts_until_it_is_set_again_or_after_a_landing() {
    let mut alert = Alert::START;
    let climb = looks(
        &mut alert,
        [1_200.0, 990.0, 1_050.0, 1_000.0, 1_200.0, 990.0],
    );
    assert_eq!(climb, [Plain, Reached, Plain, Plain, Plain, Plain]);
    // As high as before, and still another one.
    let mut minimums = baro(1_000);
    minimums.set(1_000);
    let mut again = |ground: Option<f64>| {
        if let Some(altitude) = ground {
            alert.step(minimums.in_use(), Some(altitude), Some(true));
        }
        [1_200.0, 990.0, 1_050.0].map(|altitude| {
            alert.step(minimums.in_use(), Some(altitude), Some(false));
            alert.shown().unwrap().1
        })
    };
    assert_eq!(again(None), [Plain, Reached, Plain]);
    assert_eq!(again(None), [Plain; 3]);
    assert_eq!(again(Some(500.0)), [Plain, Reached, Plain]);
}

#[test]
fn without_an_altitude_it_stays_as_it_is_and_without_a_word_of_the_ground_it_goes_on() {
    let mut alert = Alert::START;
    let minimum = baro(1_000).in_use();
    for altitude in [Some(1_200.0), Some(990.0), None] {
        alert.step(minimum, altitude, None);
    }
    assert_eq!(alert.shown(), Some((1_000, Reached)));
    alert.step(None, None, None);
    assert_eq!(alert.shown(), None);
}
