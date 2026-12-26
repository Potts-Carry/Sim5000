// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const NONE: Reading<f64> = Reading::NO_DATA;

fn is(value: f64) -> Reading<f64> {
    Reading::measured(value, value..=value)
}

fn all_fuel(tanks_lb: [Reading<f64>; MOST_TANKS]) -> Reading<f64> {
    let strip = EngineStrip {
        tanks_lb,
        ..EngineStrip::unknown(FAN)
    };
    strip.all_fuel_lb()
}

#[test]
fn the_sum_is_of_two_tanks_and_of_no_other_number() {
    assert_eq!(
        all_fuel([is(1_360.0), is(1_400.0), NONE, NONE, NONE]),
        is(2_760.0)
    );
    for tanks in [
        [NONE; MOST_TANKS],
        [is(1_360.0), NONE, NONE, NONE, NONE],
        [NONE, is(1_360.0), NONE, NONE, NONE],
        [is(1_360.0), is(1_400.0), is(10.0), NONE, NONE],
        [is(1_360.0), is(1_400.0), NONE, NONE, is(0.0)],
        [is(1_360.0), is(1_400.0), Reading::FAILED, NONE, NONE],
    ] {
        assert_eq!(all_fuel(tanks), NONE, "{tanks:?}");
    }
}

#[test]
fn a_tank_whose_sensor_has_failed_takes_the_sum_with_it() {
    let failed = Reading::FAILED;
    assert_eq!(all_fuel([failed, is(1_400.0), NONE, NONE, NONE]), failed);
    assert_eq!(all_fuel([is(1_360.0), failed, NONE, NONE, NONE]), failed);
}

/// [3: EIS-024]
///
/// The figure for Mach 0.8 is from the tables of compressible flow: one part of 1.128 of the temperature is
/// that of the still air.
#[test]
fn the_flight_warms_the_air_at_the_probe() {
    let ram = |mach, still| ram_air(Mach(mach), Celsius(still)).map(|made| made.0);
    assert_eq!(ram(0.0, 15.0), Some(15.0));
    let warmed = ram(0.8, -56.5).unwrap();
    assert!((warmed + 28.77).abs() < 0.01, "{warmed}");
    for (mach, still) in [(-0.1, 15.0), (1.1, 15.0), (0.5, -273.15), (f64::NAN, 15.0)] {
        assert_eq!(ram(mach, still), None, "{mach} {still}");
    }
}
