// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the strip of the engine indications shows: 02537-03a#s3-1.
//!
//! Every value comes from a sensor of the aircraft. One that no sensor gives has no data, and the strip says
//! so; it is never left out.

use avionics_base::readings::{Celsius, Mach};

use crate::dial::{Dial, FAN};
use crate::reading::{Reading, State};

/// How many tanks an aircraft can tell of.
pub const MOST_TANKS: usize = 5;
/// Zero degrees Celsius in kelvin.
const FREEZING_K: f64 = 273.15;

/// The values of one engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineValues {
    /// The speed of the fan in per cent.
    pub fan: Reading<f64>,
    /// The temperature between the stages of the turbine in degrees Celsius.
    pub turbine_c: Reading<f64>,
    /// The speed of the core in per cent.
    pub core: Reading<f64>,
    /// The pressure of the oil in pounds on a square inch.
    pub oil_psi: Reading<f64>,
    /// The temperature of the oil in degrees Celsius.
    pub oil_c: Reading<f64>,
    /// The fuel that it takes in pounds an hour.
    pub fuel_pph: Reading<f64>,
}

/// What the strip shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineStrip {
    /// The left and the right engine.
    pub engines: [EngineValues; 2],
    /// The scale for the speed of the fan.
    pub fan: Dial,
    /// That for the temperature between the stages of the turbine.
    pub turbine: Dial,
    /// The temperature of the air that the flight has warmed, in degrees Celsius.
    pub ram_air_c: Reading<f64>,
    /// That of the still air.
    pub still_air_c: Reading<f64>,
    /// How much warmer the still air is than in the standard atmosphere.
    pub above_standard_c: Reading<f64>,
    /// The fuel in each tank in pounds, the left one first and then the right one.
    pub tanks_lb: [Reading<f64>; MOST_TANKS],
    /// The temperature of the fuel in the left and in the right tank, in degrees Celsius.
    pub fuel_c: [Reading<f64>; 2],
}

impl EngineValues {
    /// No sensor has said anything.
    pub const UNKNOWN: Self = Self {
        fan: Reading::NO_DATA,
        turbine_c: Reading::NO_DATA,
        core: Reading::NO_DATA,
        oil_psi: Reading::NO_DATA,
        oil_c: Reading::NO_DATA,
        fuel_pph: Reading::NO_DATA,
    };
}

impl EngineStrip {
    /// A strip in an aircraft whose turbines have the scale `turbine`, before any sensor has said anything.
    #[must_use]
    pub const fn unknown(turbine: Dial) -> Self {
        Self {
            engines: [EngineValues::UNKNOWN; 2],
            fan: FAN,
            turbine,
            ram_air_c: Reading::NO_DATA,
            still_air_c: Reading::NO_DATA,
            above_standard_c: Reading::NO_DATA,
            tanks_lb: [Reading::NO_DATA; MOST_TANKS],
            fuel_c: [Reading::NO_DATA; 2],
        }
    }

    /// The fuel in the left and in the right tank.
    #[must_use]
    pub const fn sides_lb(&self) -> [Reading<f64>; 2] {
        let [left, right, ..] = self.tanks_lb;
        [left, right]
    }

    /// The fuel in both tanks together. The strip has room for two tanks, so there is no sum in an aircraft
    /// that tells of another number: it would leave out what the crew cannot see.
    #[must_use]
    pub fn all_fuel_lb(&self) -> Reading<f64> {
        let [left, right, others @ ..] = self.tanks_lb;
        if [left, right]
            .iter()
            .any(|tank| tank.state() == State::Failed)
        {
            return Reading::FAILED;
        }
        let two = others.iter().all(|tank| tank.state() == State::NoData);
        match (left.valid(), right.valid()) {
            (Some(left), Some(right)) if two => {
                Reading::measured(left + right, f64::MIN..=f64::MAX)
            }
            _ => Reading::NO_DATA,
        }
    }
}

/// The temperature that a probe finds at the Mach number `mach`, up to one, in still air of the temperature
/// `still`: that air is brought to rest at the probe, and the flight warms it by the whole of its speed.
/// None for air that cannot be.
#[must_use]
pub fn ram_air(mach: Mach, still: Celsius) -> Option<Celsius> {
    let kelvin = still.0 + FREEZING_K;
    let can_be = (0.0..=1.0).contains(&mach.0) && kelvin.is_finite() && kelvin > 0.0;
    can_be.then_some(Celsius(kelvin * (1.0 + 0.2 * mach.0 * mach.0) - FREEZING_K))
}

#[cfg(test)]
mod tests;
