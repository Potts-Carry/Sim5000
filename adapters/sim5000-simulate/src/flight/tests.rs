// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::f64::consts::FRAC_1_SQRT_2;

use avionics_base::laws::static_pressure;
use avionics_base::readings::Feet;
use glam::{DQuat, DVec3};
use sim_avionics_bay::{AirData, Attitude, SatelliteFix};
use sim_core::{SimInstant, SourceValidity, StampedReading, TICKS_PER_SECOND};
use sim_geo::{Geodetic, UtcTime};
use sim_gnss::Bounds;
use sim5000_avionics::crew::Side;
use sim5000_avionics::flight::Setting;
use sim5000_avionics::integrity::Integrity;
use sim5000_avionics::reading::State;

use super::*;
use crate::Set;
use crate::sensed::{Measured, step_with};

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

/// What the units of a side measure at `millis`, if they give anything.
pub(crate) fn measured(millis: u64, lies: Option<Attitude>, air: Option<AirData>) -> Measured {
    let now = sim(millis);
    Measured {
        attitude: lies.map(|value| StampedReading::new(value, now, SourceValidity::Valid)),
        air: air.map(|value| StampedReading::new(value, now, SourceValidity::Valid)),
        fix: None,
    }
}

/// Steps `set` at `millis` with units that measure the same on both sides.
pub(crate) fn fly(set: &mut Set, millis: u64, lies: Option<Attitude>, air: Option<AirData>) {
    step_with(set, sim(millis), [measured(millis, lies, air); 2], &[]);
}

fn shows(set: &Set) -> Flight {
    *set.flight_display(Side::Left).unwrap().unit.flight()
}

/// What the display knows after its first step.
fn first(lies: Attitude, air: AirData) -> Flight {
    let mut set = Set::switched_on(&[], [None; 5]);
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
    let mut set = Set::switched_on(&[], [None; 5]);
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
fn power_on_in_a_descent_shows_no_rate_and_then_a_right_one() {
    let mut set = Set::switched_on(&[], [None; 5]);
    for millis in (20..=10_000_u32).step_by(20) {
        // 258 feet a minute down.
        let altitude = Feet(5_000.0 - 258.0 / 60_000.0 * f64::from(millis));
        let air = AirData {
            static_pa: static_pressure(altitude),
            ..AIR
        };
        fly(&mut set, u64::from(millis), Some(LIES), Some(air));
        let seen = shows(&set);
        near(seen.altitude_ft, altitude.0, 5.0);
        if millis < 520 {
            assert_eq!(seen.vertical_speed_fpm.state(), State::NoData, "{millis}");
        } else {
            // One step of the figures on the display.
            near(seen.vertical_speed_fpm, -258.0, 50.0);
        }
    }
}

#[test]
fn a_unit_that_falls_silent_has_no_data_and_then_has_failed() {
    let mut set = Set::switched_on(&[], [None; 5]);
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

/// A fix at 500 ms, `utc_s` after midnight, of a flight at 100 m/s to the north-east on the east coast of
/// America.
pub(crate) fn fix(utc_s: f64) -> SatelliteFix {
    let bounds = Bounds {
        horizontal_m: 3.0,
        vertical_m: 5.0,
    };
    SatelliteFix {
        at: sim(500),
        // The day begins at 1,798,243,200 seconds.
        utc: UtcTime::from_unix_seconds(1_798_243_200.0 + utc_s),
        position: Geodetic::from_degrees(39.1, -75.5, 1_000.0),
        velocity_ned_m_s: DVec3::new(60.0, 80.0, 0.0),
        accuracy: bounds,
        protection: None,
        corrected: false,
        height_held: false,
    }
}

/// What the display knows at `millis` when the receiver has had `fix`.
fn with_fix(set: &mut Set, millis: u64, fix: SatelliteFix) -> Flight {
    let side = Measured {
        fix: Some(fix),
        ..Measured::default()
    };
    step_with(set, sim(millis), [side; 2], &[]);
    shows(set)
}

#[test]
fn a_receiver_gives_the_speed_over_the_ground_and_the_time() {
    let mut set = Set::switched_on(&[], [None; 5]);
    let seen = with_fix(&mut set, 500, fix(51_711.0));
    near(seen.ground_speed_kt, 194.38, 0.01);
    near(seen.utc_s, 51_711.0, 1e-3);
    // Between two fixes the time goes on, and past midnight it begins anew.
    near(
        with_fix(&mut set, 1_700, fix(51_711.0)).utc_s,
        51_712.2,
        1e-3,
    );
    let mut set = Set::switched_on(&[], [None; 5]);
    near(with_fix(&mut set, 1_500, fix(86_399.5)).utc_s, 0.5, 1e-3);
    // The last fix is too old in the end.
    let late = with_fix(&mut set, 3_000, fix(86_399.5));
    for value in [late.utc_s, late.ground_speed_kt, late.track_deg] {
        assert_eq!(value.state(), State::NoData);
    }
}

#[test]
fn the_track_is_shown_from_magnetic_north() {
    let track = |latitude_deg, north, east| {
        let mut set = Set::switched_on(&[], [None; 5]);
        let mut fix = fix(0.0);
        fix.position = Geodetic::from_degrees(latitude_deg, -75.5, 1_000.0);
        fix.velocity_ned_m_s = DVec3::new(north, east, 0.0);
        with_fix(&mut set, 500, fix).track_deg
    };
    // Magnetic north is about 12 degrees to the west there.
    near(track(39.1, 0.0, 100.0), 102.0, 0.6);
    near(track(39.1, 100.0, 0.0), 12.0, 0.6);
    near(track(39.1, 0.0, -100.0), 282.0, 0.6);
    // Past north it begins anew: from 354.3 degrees.
    near(track(39.1, 100.0, -10.0), 6.3, 0.6);
    // Around the pole nobody knows magnetic north, and a receiver that stands has no track.
    assert_eq!(track(85.0, 0.0, 100.0).state(), State::NoData);
    assert_eq!(track(39.1, 0.0, 0.0).state(), State::NoData);
}

#[test]
fn a_track_just_below_north_is_north() {
    let of = |track, east| from_magnetic(Bearing(track), Degrees(east));
    assert_eq!(of(0.0, 1e-300), Some(Bearing(0.0)));
    assert_eq!(of(10.0, 20.0), Some(Bearing(350.0)));
    assert_eq!(of(350.0, -20.0), Some(Bearing(10.0)));
    assert_eq!(of(f64::NAN, 0.0), None);
}

#[test]
fn the_temperature_makes_the_true_airspeed_and_what_is_above_the_standard() {
    let seen = first(LIES, AIR);
    near(seen.above_standard_c, 0.0, 0.01);
    near(seen.true_airspeed_kt, 250.0, 0.5);
    // At 10,000 ft the standard atmosphere has 268.34 K.
    let air = |temperature_k| AirData {
        static_pa: Some(69_681.7),
        temperature_k,
        ..AIR
    };
    let warm = first(LIES, air(Some(278.34)));
    near(warm.above_standard_c, 10.0, 0.01);
    let mach = warm.mach.valid().unwrap();
    near(
        warm.true_airspeed_kt,
        mach * 38.967 * 278.34_f64.sqrt(),
        0.1,
    );

    let blind = first(LIES, air(None));
    let broken = first(LIES, air(Some(900.0)));
    for (seen, state) in [(blind, State::NoData), (broken, State::Failed)] {
        assert_eq!(seen.above_standard_c.state(), state);
        assert_eq!(seen.true_airspeed_kt.state(), state);
        assert_eq!(seen.airspeed_kt.state(), State::Valid);
    }
}

#[test]
fn what_does_not_come_has_no_data() {
    let seen = first(LIES, AIR);
    for value in [seen.track_deg, seen.ground_speed_kt, seen.utc_s] {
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

/// [3: PFD-159]
#[test]
fn both_displays_take_the_only_receiver_that_has_a_fix() {
    let mut set = Set::switched_on(&[], [None; 5]);
    let mut after = |millis, has_fix: [bool; 2]| {
        let sides = has_fix.map(|has_fix| Measured {
            fix: has_fix.then(|| fix(51_711.0)),
            ..Measured::default()
        });
        step_with(&mut set, sim(millis), sides, &[]);
        [Side::Left, Side::Right].map(|side| {
            let flight = *set.flight_display(side).unwrap().unit.flight();
            let said = flight.notices.map(|one| one.map(|one| one.to_string()));
            (flight.ground_speed_kt.valid().is_some(), said)
        })
    };
    let nothing = [None, None, None];
    let second = [None, None, Some("BOTH ON GPS2".to_owned())];
    assert_eq!(
        after(500, [false, false]),
        [(); 2].map(|()| (false, nothing.clone()))
    );
    assert_eq!(
        after(520, [false, true]),
        [(); 2].map(|()| (true, second.clone()))
    );
    assert_eq!(
        after(540, [true, true]),
        [(); 2].map(|()| (true, nothing.clone()))
    );
}

/// What the left and the right display say of the position by satellite, and the speed over the ground that
/// they show, at `millis` when the receivers have had these fixes.
fn positions(
    set: &mut Set,
    millis: u64,
    fixes: [Option<SatelliteFix>; 2],
) -> [(Option<Integrity>, Option<f64>); 2] {
    let sides = fixes.map(|fix| Measured {
        fix,
        ..Measured::default()
    });
    step_with(set, sim(millis), sides, &[]);
    [Side::Left, Side::Right].map(|side| {
        let unit = set.flight_display(side).unwrap().unit;
        let speed = unit.flight().ground_speed_kt.valid();
        (unit.integrity(), speed.map(f64::round))
    })
}

/// A fix for which the receiver vouches, at 100 m/s, and one for which it does not, at 50 m/s.
fn two_fixes() -> [SatelliteFix; 2] {
    let mut good = fix(0.0);
    good.protection = Some(good.accuracy);
    let mut other = fix(0.0);
    other.velocity_ned_m_s = DVec3::new(30.0, 40.0, 0.0);
    [good, other]
}

/// [3: PFD-148, PFD-168]
#[test]
fn a_position_is_lost_when_it_is_missing_too_old_or_not_vouched_for() {
    let [good, other] = two_fixes();
    let mut set = Set::switched_on(&[], [None; 5]);
    let mut said = |millis, fix| positions(&mut set, millis, [fix; 2]).map(|(said, _)| said);
    let lost = [Some(Integrity::Lost); 2];
    assert_eq!(said(500, None), lost);
    assert_eq!(said(520, Some(good)), [None; 2]);
    assert_eq!(said(540, Some(other)), lost);
    assert_eq!(said(560, Some(good)), [Some(Integrity::Restored); 2]);
    // The receiver gives nothing new any more.
    assert_eq!(said(3_600, Some(good)), lost);
}

/// [3: PFD-159]
#[test]
fn both_displays_take_the_receiver_that_vouches_for_its_position() {
    let [good, other] = two_fixes();
    let (good, other) = (Some(good), Some(other));
    let mut set = Set::switched_on(&[], [None; 5]);
    let lost = Some(Integrity::Lost);
    let mut after = |millis, fixes| positions(&mut set, millis, fixes);
    assert_eq!(after(500, [other, good]), [(None, Some(194.0)); 2]);
    assert_eq!(after(520, [good, other]), [(None, Some(194.0)); 2]);
    // When neither does, each display stays with its own, and one that gives any is better than none.
    assert_eq!(after(540, [other, other]), [(lost, Some(97.0)); 2]);
    assert_eq!(after(560, [None, other]), [(lost, Some(97.0)); 2]);
}
