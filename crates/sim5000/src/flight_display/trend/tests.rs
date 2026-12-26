// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{AirData, Message, Range, Reading as Told, UnitKind};
use avionics_base::step::Clock;
use avionics_base::time::Time;
use sim5000_avionics::flight::Flight;
use sim5000_avionics::unit::FlightUnit;

use super::*;
use crate::FlightDisplay;
use crate::flight_display::Instrument;
use crate::seen::{Seen, areas, is, on};

/// Units for a knot and for a foot on the tapes.
const KNOT: f32 = 6.38;
const FOOT: f32 = 0.466;

/// Left, right, upper and lower end of each magenta area.
fn lines(seen: &[Seen]) -> Vec<[f32; 4]> {
    let ends = |corners: Vec<[f32; 2]>| {
        let of = |axis: usize| {
            let along = corners.iter().map(move |at| at[axis]);
            [
                along.clone().fold(f32::INFINITY, f32::min),
                along.fold(f32::NEG_INFINITY, f32::max),
            ]
        };
        let ([left, right], [top, low]) = (of(0), of(1));
        [left, right, top, low]
    };
    areas(seen, MAGENTA).into_iter().map(ends).collect()
}

/// The line of `instrument` in `flight`, after the airspeed has become `faster` knots faster each second
/// for two seconds until it is that of the flight.
fn line(instrument: Instrument, flight: Flight, faster: f64) -> Option<[f32; 4]> {
    let mut unit = FlightUnit::START;
    let mut clock = Clock::new();
    for step in 0..=100_u32 {
        let now = Time::from_micros(u64::from(step) * 20_000 + 20_000);
        let tick = clock.tick(now).unwrap();
        let speed = flight.airspeed_kt.valid();
        let speed = speed.map(|last| last - faster * f64::from(100 - step) * 0.02);
        let range = Range::new(-100.0, 600.0).unwrap();
        let air = AirData {
            airspeed: speed.map_or(Told::no_data(), |speed| Told::measured(speed, range)),
            ..AirData::default()
        };
        let said = Message::measured(now, UnitKind::AirData, 1, air);
        unit.step(&flight);
        unit.hear_air(&tick, Some(&said));
    }
    let frame = FlightDisplay::new().unwrap().picture(&unit).unwrap().frame;
    let found = lines(&on(instrument, &frame));
    assert!(found.len() <= 1);
    found.first().copied()
}

fn is_near(one: Option<[f32; 4]>, other: [f32; 4]) {
    let one = one.unwrap();
    let far = one.iter().zip(other).map(|(a, b)| (a - b).abs());
    assert!(far.fold(0.0, f32::max) < 0.1, "{one:?} is not {other:?}");
}

/// [3: PFD-021, PFD-165]
#[test]
fn the_airspeed_has_a_line_from_the_pointer_to_the_airspeed_of_soon() {
    let at = |airspeed: f64, faster: f64| {
        let flight = Flight {
            airspeed_kt: is(airspeed),
            ..Flight::UNKNOWN
        };
        line(Instrument::Airspeed, flight, faster)
    };
    let (left, right) = (593.0, 602.0);
    is_near(at(172.0, 2.0), [left, right, MIDDLE - 12.0 * KNOT, MIDDLE]);
    is_near(at(172.0, -4.0), [left, right, MIDDLE, MIDDLE + 24.0 * KNOT]);
    // It ends at the end of the tape, and where the scale begins.
    is_near(at(172.0, 20.0), [left, right, 157.0, MIDDLE]);
    is_near(at(45.0, -2.0), [left, right, MIDDLE, MIDDLE + 5.0 * KNOT]);
    assert_eq!(at(38.0, 2.0), None);
    assert_eq!(at(172.0, 0.0), None);
}

/// [3: PFD-039, PFD-166]
#[test]
fn the_altitude_has_a_line_from_the_pointer_to_the_altitude_of_soon() {
    let at = |altitude, rate| {
        let flight = Flight {
            altitude_ft: altitude,
            vertical_speed_fpm: rate,
            ..Flight::UNKNOWN
        };
        line(Instrument::Altitude, flight, 0.0)
    };
    let (left, right) = (1318.5, 1327.5);
    let high = is(1_550.0);
    is_near(
        at(high, is(-800.0)),
        [left, right, MIDDLE, MIDDLE + 80.0 * FOOT],
    );
    is_near(
        at(high, is(50.0)),
        [left, right, MIDDLE - 5.0 * FOOT, MIDDLE],
    );
    is_near(at(high, is(9_000.0)), [left, right, 156.5, MIDDLE]);
    let no = sim5000_avionics::reading::Reading::NO_DATA;
    assert_eq!(at(high, is(49.0)), None);
    assert_eq!(at(high, no), None);
    assert_eq!(at(no, is(800.0)), None);
}
