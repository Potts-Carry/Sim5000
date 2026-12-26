// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which value of the sensors goes where on the strip of the engine indications.
//!
//! What is fitted is what the simulator's aircraft really tells. Its gauges have a figure for everything, and
//! where the flight model has none that figure is made up: the oil would be at 21 degrees and without
//! pressure. So the oil has no sensors here, and the strip shows that. The ranges are those of the sensors,
//! never limits of the aircraft; basis: assumed.

use avionics_base::laws::above_standard;
use avionics_base::time::Time;
use avionics_simulate::{EngineSensors, Powerplant};
use sim5000_avionics::dial::Dial;
use sim5000_avionics::reading::Reading;
use sim5000_avionics::strip::{EngineStrip, EngineValues, MOST_TANKS, ram_air};

use crate::flight::{of_both, range, shown};
use crate::sensed::{Sensed, Sources};

/// The unit that hears two engines and the tanks. The deck asks for every tank that the simulator can tell
/// of, so that it sees when there are not two.
pub(crate) const POWERPLANT: Powerplant = Powerplant {
    engines: 2,
    each: EngineSensors {
        fan_speed: Some(range(0.0, 130.0)),
        core_speed: Some(range(0.0, 130.0)),
        turbine_temperature: Some(range(0.0, 1_300.0)),
        fuel_flow: Some(range(0.0, 10_000.0)),
        oil_pressure: Some(range(0.0, 200.0)),
        ..EngineSensors::NONE
    },
    tanks: MOST_TANKS,
    fuel: Some(range(0.0, 20_000.0)),
};

/// The scale for the temperature between the stages of the turbine. Basis: assumed. The flight model of the
/// aircraft goes up to 955 degrees, beyond the scale of the original's example, and nobody has said what its
/// limits are. So the scale has none, and no colour says that a value is right or wrong.
const TURBINE: Dial = Dial {
    scale: &[[0.0, -120.0], [1_000.0, 120.0]],
    limits: None,
};

/// What the strip is told by what is `sensed`.
pub(crate) fn strip(sensed: &Sensed) -> EngineStrip {
    let now = sensed.now;
    let mut strip = EngineStrip::unknown(TURBINE);
    for (values, engine) in strip.engines.iter_mut().zip(sensed.centre.engines) {
        if let Some(engine) = engine.map(|message| message.read_at(now)) {
            *values = EngineValues {
                fan: shown(engine.fan_speed),
                turbine_c: shown(engine.turbine_temperature),
                core: shown(engine.core_speed),
                oil_psi: shown(engine.oil_pressure),
                oil_c: shown(engine.oil_temperature),
                fuel_pph: shown(engine.fuel_flow),
            };
        }
    }
    let [left_c, right_c, ..] = sensed.centre.tanks.map(|tank| {
        tank.map_or(Reading::NO_DATA, |message| {
            shown(message.read_at(now).temperature)
        })
    });
    strip.fuel_c = [left_c, right_c];
    strip.tanks_lb = sensed
        .centre
        .tanks
        .map(|tank| tank.map_or(Reading::NO_DATA, |message| shown(message.read_at(now).fuel)));
    let left = air(now, &sensed.left);
    let air = if left.iter().any(|value| value.valid().is_some()) {
        left
    } else {
        air(now, &sensed.right)
    };
    [strip.ram_air_c, strip.still_air_c, strip.above_standard_c] = air;
    strip
}

/// The temperature of the air at a probe, that of the still air, and how far that is from the standard
/// atmosphere, by the air data unit of one side.
///
/// The original has the first from a probe at an engine, and takes either side's. The simulator has no such
/// probe, so it is worked out from the still air and the Mach number; basis: assumed.
fn air(now: Time, side: &Sources) -> [Reading<f64>; 3] {
    let Some(air) = side.air.map(|message| message.read_at(now)) else {
        return [Reading::NO_DATA; 3];
    };
    let still = air.outside_temperature;
    [
        of_both(air.mach, still, ram_air),
        shown(still),
        of_both(air.pressure_altitude, still, above_standard),
    ]
}

#[cfg(test)]
mod tests;
