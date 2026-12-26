// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which value of the sensors goes where on the displays.
//!
//! The ranges are those of the units, never limits of the aircraft. Basis: assumed; no paper that may be
//! named here says them.

use avionics_base::readings::{self as told, Quantity, Range, State};
use avionics_simulate::Ranges;
use sim5000_avionics::flight::{Flight, Setting};
use sim5000_avionics::reading::Reading;

use crate::sensed::Sensed;

/// What the units of this deck can measure. It does not show the last three yet, and the last two are of a
/// satellite receiver, which it does not read.
pub(crate) const RANGES: Ranges = Ranges {
    side_force: range(-6.0, 6.0),
    turn: range(-200.0, 200.0),
    airspeed: range(0.0, 600.0),
    mach: range(0.0, 1.0),
    pressure_altitude: range(-2_000.0, 60_000.0),
    vertical_speed: range(-20_000.0, 20_000.0),
    outside_temperature: range(-90.0, 70.0),
    height_above_sea: range(-2_000.0, 60_000.0),
    ground_speed: range(0.0, 1_000.0),
};

/// From one end to the other, in whatever order they come. Ends that are no numbers do not compile in a
/// constant, since turning them round never ends.
const fn range<Q: Quantity>(one: f64, other: f64) -> Range<Q> {
    match Range::new(one, other) {
        Some(found) => found,
        None => range(other, one),
    }
}

/// What the displays are told of `sensed`. What it does not speak of has no data, and a message that is too
/// old has none either.
///
/// The crew cannot set the altimeter yet, so it stands at standard pressure, and the display says so. The
/// track is measured against true north and the display wants magnetic north, so it is not shown yet.
pub(crate) fn flight(sensed: &Sensed) -> Flight {
    let mut flight = Flight {
        setting: Some(Setting::Standard),
        ..Flight::UNKNOWN
    };
    if let Some(attitude) = sensed.attitude.map(|message| message.read_at(sensed.now)) {
        flight.pitch_deg = shown(attitude.pitch);
        flight.bank_deg = shown(attitude.bank);
        flight.side_force_g = shown(attitude.side_force);
        flight.turn_rate_deg_s = shown(attitude.turn);
    }
    if let Some(heading) = sensed.heading.map(|message| message.read_at(sensed.now)) {
        flight.heading_deg = shown(heading.magnetic);
    }
    if let Some(air) = sensed.air.map(|message| message.read_at(sensed.now)) {
        flight.airspeed_kt = shown(air.airspeed);
        flight.mach = shown(air.mach);
        flight.altitude_ft = shown(air.pressure_altitude);
        flight.vertical_speed_fpm = shown(air.vertical_speed);
    }
    flight
}

/// The same reading for the displays. Its range was checked where it was made. The value of a unit that
/// tests itself is made up and not shown.
fn shown<Q: Quantity>(reading: told::Reading<Q>) -> Reading<f64> {
    match (reading.state(), reading.valid()) {
        (State::Valid, Some(value)) => Reading::measured(value.value(), f64::MIN..=f64::MAX),
        (State::Failed(_), _) => Reading::FAILED,
        _ => Reading::NO_DATA,
    }
}

#[cfg(test)]
pub(crate) mod tests;
