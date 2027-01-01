// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_avionics_bay::AirData;
use sim_core::analog::auxiliary::EngineSources;
use sim_core::{AirframeArticulation, EngineReadout};
use sim5000_avionics::dial::{Band, FAN};
use sim5000_avionics::reading::State;

use super::*;
use crate::Set;
use crate::flight::tests::{AIR, measured, sim};
use crate::sensed::{Measured, step_in};

/// The gauges of an aircraft with two turbofans and `pounds` in its tanks. Those of the oil have what the
/// simulator puts there without a flight model of it.
fn flown(pounds: [Option<f64>; 5]) -> AirframeArticulation {
    let engine = |fan, core, turbine, gallons| EngineReadout {
        n1_pct: fan,
        n2_pct: core,
        itt_deg_c: turbine,
        fuel_flow_gph: gallons,
        sources: EngineSources {
            flow: true,
            ..EngineSources::default()
        },
        ..EngineReadout::default()
    };
    let mut airframe = AirframeArticulation::default();
    let gauges = &mut airframe.gauges;
    gauges.engine_count = 2;
    gauges.engines[0] = engine(90.0, 85.0, 600.0, 100.0);
    gauges.engines[1] = engine(80.0, 75.0, 500.0, 50.0);
    gauges.fuel_lb_per_gal = 6.7;
    gauges.fuel_tanks_lbs = pounds;
    airframe
}

const TWO: [Option<f64>; 5] = [Some(2_750.0), Some(2_650.0), None, None, None];

/// What the strip shows after a step in which the air data units say `air`.
fn shown(airframe: &AirframeArticulation, air: [Option<AirData>; 2]) -> EngineStrip {
    let mut set = Set::switched_on(&[], [None; 5]);
    let sides: [Measured; 2] = air.map(|air| measured(20, None, air));
    step_in(&mut set, sim(20), sides, &[], airframe);
    set.multi_function().unwrap().unit.strip
}

fn near(value: Reading<f64>, wanted: f64) {
    let value = value.valid().unwrap();
    assert!((value - wanted).abs() < 0.01, "{value} is not {wanted}");
}

#[test]
fn each_engine_has_its_own_values() {
    let strip = shown(&flown(TWO), [None; 2]);
    let wanted = [[90.0, 85.0, 600.0, 670.0], [80.0, 75.0, 500.0, 335.0]];
    for (engine, wanted) in strip.engines.iter().zip(wanted) {
        let values = [engine.fan, engine.core, engine.turbine_c, engine.fuel_pph];
        for (value, wanted) in values.into_iter().zip(wanted) {
            near(value, wanted);
        }
    }
}

#[test]
fn what_the_simulator_makes_up_is_shown_as_missing() {
    let strip = shown(&flown(TWO), [None; 2]);
    for engine in strip.engines {
        for value in [engine.oil_psi, engine.oil_c] {
            assert_eq!(value.state(), State::NoData);
        }
    }
    for value in strip.fuel_c {
        assert_eq!(value.state(), State::NoData);
    }
}

#[test]
fn an_aircraft_with_one_engine_has_no_right_one() {
    let mut airframe = flown(TWO);
    airframe.gauges.engine_count = 1;
    let [left, right] = shown(&airframe, [None; 2]).engines;
    near(left.fan, 90.0);
    assert_eq!(right, EngineValues::UNKNOWN);
}

#[test]
fn the_fuel_is_that_of_two_tanks() {
    let strip = shown(&flown(TWO), [None; 2]);
    let [left, right] = strip.sides_lb();
    near(left, 2_750.0);
    near(right, 2_650.0);
    near(strip.all_fuel_lb(), 5_400.0);
    let [one, other, ..] = TWO;
    for tanks in [
        [one, other, Some(0.0), None, None],
        [one, None, None, None, None],
        [None; 5],
    ] {
        let strip = shown(&flown(tanks), [None; 2]);
        assert_eq!(strip.all_fuel_lb().state(), State::NoData, "{tanks:?}");
    }
}

#[test]
fn a_sensor_that_talks_nonsense_has_failed() {
    let mut airframe = flown([Some(-5.0), Some(2_650.0), None, None, None]);
    airframe.gauges.engines[0].n1_pct = f64::NAN;
    airframe.gauges.engines[1].itt_deg_c = 5_000.0;
    let strip = shown(&airframe, [None; 2]);
    let [left, right] = strip.engines;
    for value in [left.fan, right.turbine_c, strip.all_fuel_lb()] {
        assert_eq!(value.state(), State::Failed);
    }
    near(right.fan, 80.0);
}

#[test]
fn the_air_is_that_of_the_left_side_and_of_the_right_one_without_it() {
    let warm = AirData {
        temperature_k: Some(298.15),
        ..AIR
    };
    let still = |air| shown(&flown(TWO), air).still_air_c;
    near(still([Some(AIR), Some(warm)]), 15.0);
    near(still([None, Some(warm)]), 25.0);
    assert_eq!(still([None; 2]).state(), State::NoData);
    let strip = shown(&flown(TWO), [Some(warm), None]);
    near(strip.above_standard_c, 10.0);
    // 250 knots at the sea are Mach 0.378: 298.15 K are warmed by 0.2 of its square.
    let mach = 250.0 / 661.479;
    near(strip.ram_air_c, 25.0 + 298.15 * 0.2 * mach * mach);
}

#[test]
fn values_that_are_not_renewed_do_not_stay() {
    let mut set = Set::switched_on(&[], [None; 5]);
    let sides = [Measured::default(); 2];
    step_in(&mut set, sim(20), sides, &[], &flown(TWO));
    let strip = set.multi_function().unwrap().unit.strip;
    near(strip.engines[0].fan, 90.0);
    let mut airframe = flown(TWO);
    airframe.gauges.engine_count = 0;
    step_in(&mut set, sim(40), sides, &[], &airframe);
    let strip = set.multi_function().unwrap().unit.strip;
    assert_eq!(strip.engines, [EngineValues::UNKNOWN; 2]);
}

#[test]
fn the_scale_of_the_turbine_goes_as_far_as_the_aircraft_and_names_no_limit() {
    assert_eq!(
        TURBINE.degrees(955.0).map(|degrees| degrees < 120.0),
        Some(true)
    );
    assert_eq!(TURBINE.limits, None);
}

#[test]
fn full_power_of_the_fan_is_no_caution() {
    // The flight model of the aircraft goes no higher than 96.8 per cent.
    let [left, _] = shown(&flown(TWO), [None; 2]).engines;
    assert_eq!(
        left.fan.valid().map(|fan| FAN.band(fan)),
        Some(Band::Normal)
    );
    assert_eq!(FAN.band(96.8), Band::Normal);
}
