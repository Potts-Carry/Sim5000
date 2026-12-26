// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a display unit knows and remembers. It changes in a step of the avionics and nowhere else, so a
//! picture can be drawn twice, late or not at all, and a flight that is taken back repeats itself.

use avionics_base::readings::{AirData, Message};
use avionics_base::step::Tick;
use avionics_base::time::Time;

use crate::airspeed_trend::AirspeedTrend;
use crate::flight::Flight;
use crate::integrity::{Integrity, Watch};
use crate::minimums::{Alert, Look};

/// The state of a unit that shows the flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightUnit {
    flight: Flight,
    mach_is_shown: bool,
    minimum: Alert,
    airspeed_trend: AirspeedTrend,
    position: Watch,
}

impl FlightUnit {
    /// A unit that has just started.
    pub const START: Self = Self {
        flight: Flight::UNKNOWN,
        mach_is_shown: false,
        minimum: Alert::START,
        airspeed_trend: AirspeedTrend::START,
        position: Watch::Never,
    };

    /// Goes on to what is known of the flight now.
    ///
    /// The Mach number comes at 0.450 and goes below 0.4. While no number comes none is shown and nothing
    /// is changed: only a number says that the aircraft has become slower.
    pub fn step(&mut self, flight: &Flight) {
        self.flight = *flight;
        if let Some(mach) = flight.mach.valid() {
            self.mach_is_shown = mach >= if self.mach_is_shown { 0.4 } else { 0.45 };
        }
        let altitude = flight.altitude_ft.valid();
        self.minimum
            .step(flight.minimum, altitude, flight.on_ground);
    }

    /// Hears in every step what the unit says whose airspeed the display shows. The trend of the airspeed goes
    /// by the instants of its measurements, which a flight does not have.
    pub fn hear_air(&mut self, tick: &Tick, air: Option<&Message<AirData>>) {
        self.airspeed_trend.step(tick, air);
    }

    /// Hears in every step whether the position by satellite that the display goes by is good enough.
    pub fn hear_position(&mut self, now: Time, is_good: bool) {
        self.position.step(now, is_good);
    }

    /// What there is to say of the position by satellite.
    #[must_use]
    pub const fn integrity(&self) -> Option<Integrity> {
        self.position.shown()
    }

    /// How many knots faster the aircraft will be in six seconds. None while the airspeed stays, on the ground,
    /// and while it is not known.
    #[must_use]
    pub fn airspeed_trend_kt(&self) -> Option<f64> {
        let trend = self.airspeed_trend.knots();
        trend.filter(|_| self.flight.on_ground != Some(true))
    }

    /// The flight as it was in the last step.
    #[must_use]
    pub fn flight(&self) -> &Flight {
        &self.flight
    }

    /// The Mach number, while it is to be shown.
    #[must_use]
    pub fn shown_mach(&self) -> Option<f64> {
        self.flight.mach.valid().filter(|_| self.mach_is_shown)
    }

    /// The minimum altitude in feet and how it looks, if there is one.
    #[must_use]
    pub fn minimum(&self) -> Option<(u16, Look)> {
        self.minimum.shown()
    }
}

#[cfg(test)]
mod tests;
