// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::f64::consts::FRAC_1_SQRT_2;

use avionics_base::laws::static_pressure;
use avionics_base::readings::Feet;
use glam::{DQuat, DVec3};
use sim_avionics_bay::{AirData, Attitude};
use sim_core::{SimInstant, SourceValidity, StampedReading, TICKS_PER_SECOND};
use sim5000_avionics::reading::State;
use sim5000_avionics::screens::Display;

use super::*;
use crate::Set;
use crate::sensed::step_with;

/// Level flight to magnetic north, as the sensors of the simulator measure it.
pub(crate) const LIES: Attitude = Attitude {
    body_to_level: DQuat::IDENTITY,
    rates_body_rad_s: DVec3::ZERO,
    specific_force_m_s2: Some(DVec3::new(0.0, 0.0, -9.806_65)),
};

/// The air at sea level, and 250 knots.
pub(crate) const AIR: AirData = AirData {
    static_pa: Some(101_325.0),
    impact_pa: Some(10_498.2),
    temperature_k: Some(288.15),
};

/// The instant `millis` after the start of the flight.
pub(crate) fn sim(millis: u64) -> SimInstant {
    SimInstant::from_ticks_u128(u128::from(TICKS_PER_SECOND) / 1_000 * u128::from(millis))
}

/// Steps `set` at `millis` with two units that measure then, if they give anything.
pub(crate) fn fly(set: &mut Set, millis: u64, lies: Option<Attitude>, air: Option<AirData>) {
    let now = sim(millis);
    let lies = lies.map(|value| StampedReading::new(value, now, SourceValidity::Valid));
    let air = air.map(|value| StampedReading::new(value, now, SourceValidity::Valid));
    step_with(set, now, lies, air);
}

fn shows(set: &Set) -> Flight {
    *set.unit(Display::LeftFlight).unwrap().unit.flight()
}

/// What the display knows after its first step.
fn first(lies: Attitude, air: AirData) -> Flight {
    let mut set = Set::switched_on(&[], None);
    fly(&mut set, 20, Some(lies), Some(air));
    shows(&set)
}

fn near(value: Reading<f64>, wanted: f64, by: f64) {
    let value = value.valid().unwrap();
    assert!((value - wanted).abs() < by, "{value} is not {wanted}");
}

#[test]
fn every_axis_goes_where_it_belongs() {
    let lies = |axis: DVec3, degrees: f64| {
        let body_to_level = DQuat::from_axis_angle(axis, degrees.to_radians());
        first(
            Attitude {
                body_to_level,
                ..LIES
            },
            AIR,
        )
    };
    near(lies(DVec3::X, 30.0).bank_deg, 30.0, 0.01);
    near(lies(DVec3::X, 30.0).pitch_deg, 0.0, 0.01);
    near(lies(DVec3::Y, 10.0).pitch_deg, 10.0, 0.01);
    near(lies(DVec3::Y, 10.0).bank_deg, 0.0, 0.01);
    near(lies(DVec3::Z, 90.0).heading_deg, 90.0, 0.01);
    near(lies(DVec3::Z, -90.0).heading_deg, 270.0, 0.01);
}

#[test]
fn turn_slip_and_altitude_have_their_signs() {
    let lies = Attitude {
        rates_body_rad_s: DVec3::new(0.0, 0.0, 3_f64.to_radians()),
        specific_force_m_s2: Some(DVec3::new(0.0, 0.980_665, -9.806_65)),
        ..LIES
    };
    let air = AirData {
        static_pa: Some(69_681.7),
        ..AIR
    };
    let seen = first(lies, air);
    near(seen.turn_rate_deg_s, 3.0, 0.01);
    near(seen.side_force_g, 0.1, 0.01);
    // 10,000 ft in the tables of the standard atmosphere.
    near(seen.altitude_ft, 10_000.0, 1.0);
    assert_eq!(seen.setting, Some(Setting::Standard));
}

#[test]
fn the_speeds_come_from_the_pressures() {
    // At sea level the Mach number is the airspeed over that of sound, 661.5 knots.
    let seen = first(LIES, AIR);
    near(seen.airspeed_kt, 250.0, 0.1);
    near(seen.mach, 250.0 / 661.5, 0.001);
}

#[test]
fn a_steady_climb_is_shown_as_one() {
    let mut set = Set::switched_on(&[], None);
    for step in 1..=1_500_u32 {
        // 1,200 feet a minute.
        let altitude = Feet(5_000.0 + 0.4 * f64::from(step));
        let air = AirData {
            static_pa: static_pressure(altitude),
            ..AIR
        };
        fly(&mut set, u64::from(step) * 20, Some(LIES), Some(air));
        if step == 1 {
            let state = shows(&set).vertical_speed_fpm.state();
            assert_eq!(state, State::NoData, "one pressure is no climb");
        }
    }
    near(shows(&set).vertical_speed_fpm, 1_200.0, 5.0);
    near(shows(&set).altitude_ft, 5_600.0, 5.0);
}

#[test]
fn a_unit_that_falls_silent_has_no_data_and_then_has_failed() {
    let mut set = Set::switched_on(&[], None);
    fly(&mut set, 20, Some(LIES), Some(AIR));
    let mut after = |millis| {
        fly(&mut set, millis, None, None);
        let flight = shows(&set);
        [flight.pitch_deg, flight.heading_deg, flight.airspeed_kt].map(Reading::state)
    };
    assert_eq!(after(40), [State::Valid; 3]);
    assert_eq!(after(400), [State::NoData, State::NoData, State::Valid]);
    assert_eq!(after(900), [State::Failed, State::Failed, State::NoData]);
    assert_eq!(after(1_100), [State::Failed; 3]);
}

#[test]
fn what_does_not_come_yet_has_no_data() {
    let seen = first(LIES, AIR);
    for value in [seen.track_deg, seen.true_airspeed_kt, seen.ground_speed_kt] {
        assert_eq!(value.state(), State::NoData);
    }
}

#[test]
fn a_sensor_that_is_not_there_has_no_data_and_one_that_talks_nonsense_has_failed() {
    let lies = Attitude {
        specific_force_m_s2: None,
        ..LIES
    };
    let air = AirData {
        static_pa: None,
        impact_pa: None,
        temperature_k: None,
    };
    let gone = first(lies, air);
    for value in [gone.side_force_g, gone.altitude_ft, gone.airspeed_kt] {
        assert_eq!(value.state(), State::NoData);
    }
    near(gone.pitch_deg, 0.0, 0.01);

    let lies = Attitude {
        body_to_level: DQuat::from_xyzw(0.0, 0.0, 0.0, 0.0),
        specific_force_m_s2: Some(DVec3::new(0.0, f64::NAN, 0.0)),
        ..LIES
    };
    let air = AirData {
        static_pa: Some(-1.0),
        impact_pa: Some(f64::NAN),
        ..AIR
    };
    let broken = first(lies, air);
    for value in [
        broken.pitch_deg,
        broken.bank_deg,
        broken.heading_deg,
        broken.turn_rate_deg_s,
        broken.side_force_g,
        broken.altitude_ft,
        broken.airspeed_kt,
    ] {
        assert_eq!(value.state(), State::Failed);
    }
}

#[test]
fn straight_up_there_is_no_rate_of_turn_and_nothing_has_failed() {
    let lies = Attitude {
        body_to_level: DQuat::from_xyzw(0.0, FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2),
        rates_body_rad_s: DVec3::splat(0.1),
        ..LIES
    };
    let seen = first(lies, AIR);
    assert_eq!(seen.turn_rate_deg_s.state(), State::NoData);
    near(seen.pitch_deg, 90.0, 0.01);
}
