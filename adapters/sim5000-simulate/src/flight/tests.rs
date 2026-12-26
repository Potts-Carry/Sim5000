// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::time::Time;
use sim5000_avionics::reading::State;

use super::*;

/// Level flight to magnetic north at sea level.
pub(crate) const LEVEL: Sensed = Sensed {
    now: Time::START,
    left_has_power: true,
    to_level: [1.0, 0.0, 0.0, 0.0],
    rates_rad_s: [0.0; 3],
    force_m_s2: Some([0.0, 0.0, -9.806_65]),
    static_pa: Some(101_325.0),
};

/// The rotation by `degrees` about the axis `forward`, `right` or `down`, by its place.
fn about(axis: usize, degrees: f64) -> [f64; 4] {
    let half = degrees.to_radians() / 2.0;
    let mut turned = [half.cos(), 0.0, 0.0, 0.0];
    turned[axis + 1] = half.sin();
    turned
}

fn near(value: Reading<f64>, wanted: f64) {
    let value = value.valid().unwrap();
    assert!((value - wanted).abs() < 0.01, "{value} is not {wanted}");
}

#[test]
fn every_axis_goes_where_it_belongs() {
    let lies = |axis, degrees| {
        flight(&Sensed {
            to_level: about(axis, degrees),
            ..LEVEL
        })
    };
    near(lies(0, 30.0).bank_deg, 30.0);
    near(lies(0, 30.0).pitch_deg, 0.0);
    near(lies(1, 10.0).pitch_deg, 10.0);
    near(lies(1, 10.0).bank_deg, 0.0);
    near(lies(2, 90.0).heading_deg, 90.0);
    near(lies(2, -90.0).heading_deg, 270.0);
}

#[test]
fn turn_slip_and_altitude_have_their_signs() {
    let seen = flight(&Sensed {
        rates_rad_s: [0.0, 0.0, 3_f64.to_radians()],
        force_m_s2: Some([0.0, 0.980_665, -9.806_65]),
        static_pa: Some(69_681.7),
        ..LEVEL
    });
    near(seen.turn_rate_deg_s, 3.0);
    near(seen.side_force_g, 0.1);
    // 10,000 ft in the tables of the standard atmosphere.
    let altitude = seen.altitude_ft.valid().unwrap();
    assert!((altitude - 10_000.0).abs() < 1.0, "{altitude}");
    assert_eq!(seen.setting, Some(Setting::Standard));
}

#[test]
fn what_does_not_come_yet_has_no_data() {
    let seen = flight(&LEVEL);
    for value in [
        seen.airspeed_kt,
        seen.mach,
        seen.vertical_speed_fpm,
        seen.track_deg,
    ] {
        assert_eq!(value.state(), State::NoData);
    }
}

#[test]
fn a_sensor_that_is_not_there_has_no_data_and_one_that_talks_nonsense_has_failed() {
    let gone = flight(&Sensed {
        force_m_s2: None,
        static_pa: None,
        ..LEVEL
    });
    assert_eq!(gone.side_force_g.state(), State::NoData);
    assert_eq!(gone.altitude_ft.state(), State::NoData);
    near(gone.pitch_deg, 0.0);

    let broken = flight(&Sensed {
        to_level: [0.0; 4],
        force_m_s2: Some([0.0, f64::NAN, 0.0]),
        static_pa: Some(-1.0),
        ..LEVEL
    });
    for value in [
        broken.pitch_deg,
        broken.bank_deg,
        broken.heading_deg,
        broken.turn_rate_deg_s,
        broken.side_force_g,
        broken.altitude_ft,
    ] {
        assert_eq!(value.state(), State::Failed);
    }
}

#[test]
fn straight_up_there_is_no_rate_of_turn_and_nothing_has_failed() {
    let seen = flight(&Sensed {
        to_level: about(1, 90.0),
        rates_rad_s: [0.1; 3],
        ..LEVEL
    });
    assert_eq!(seen.turn_rate_deg_s.state(), State::NoData);
    near(seen.pitch_deg, 90.0);
}
