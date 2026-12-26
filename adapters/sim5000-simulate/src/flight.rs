// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which value of the sensors goes where on the displays.
//!
//! The ranges are those of the units, never limits of the aircraft. Basis: assumed; no paper that may be
//! named here says them.

use std::ops::RangeInclusive;

use avionics_base::laws::{Lie, pressure_altitude, side_force};
use sim5000_avionics::flight::{Flight, Setting};
use sim5000_avionics::reading::Reading;

use crate::sensed::Sensed;

const PITCH_DEG: RangeInclusive<f64> = -90.0..=90.0;
const BANK_DEG: RangeInclusive<f64> = -180.0..=180.0;
const HEADING_DEG: RangeInclusive<f64> = 0.0..=360.0;
const SIDE_FORCE_G: RangeInclusive<f64> = -6.0..=6.0;
const TURN_DEG_S: RangeInclusive<f64> = -200.0..=200.0;
const ALTITUDE_FT: RangeInclusive<f64> = -2_000.0..=60_000.0;

/// What the displays are told of `sensed`. What it does not speak of has no data.
///
/// The crew cannot set the altimeter yet, so it stands at standard pressure, and the display says so.
pub(crate) fn flight(sensed: &Sensed) -> Flight {
    let mut flight = Flight {
        setting: Some(Setting::Standard),
        ..Flight::UNKNOWN
    };
    match Lie::of(sensed.to_level) {
        Some(lie) => {
            flight.pitch_deg = Reading::measured(lie.pitch().0, PITCH_DEG);
            flight.bank_deg = Reading::measured(lie.bank().0, BANK_DEG);
            flight.heading_deg = Reading::measured(lie.heading().0, HEADING_DEG);
            // Near the vertical there is no rate of turn, and nothing is broken.
            if let Some(turn) = lie.turn(sensed.rates_rad_s) {
                flight.turn_rate_deg_s = Reading::measured(turn.0, TURN_DEG_S);
            }
        }
        None => {
            flight.pitch_deg = Reading::FAILED;
            flight.bank_deg = Reading::FAILED;
            flight.heading_deg = Reading::FAILED;
            flight.turn_rate_deg_s = Reading::FAILED;
        }
    }
    if let Some([_, right, _]) = sensed.force_m_s2 {
        let force = side_force(right).map(|force| force.0);
        flight.side_force_g = known(force, SIDE_FORCE_G);
    }
    if let Some(static_pa) = sensed.static_pa {
        let altitude = pressure_altitude(static_pa).map(|altitude| altitude.0);
        flight.altitude_ft = known(altitude, ALTITUDE_FT);
    }
    flight
}

/// What a law made of a measurement. Where it has no result the measurement cannot be true.
fn known(value: Option<f64>, range: RangeInclusive<f64>) -> Reading<f64> {
    value.map_or(Reading::FAILED, |value| Reading::measured(value, range))
}

#[cfg(test)]
pub(crate) mod tests;
