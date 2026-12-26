// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How much faster the aircraft will be soon: 02537-03a#s2-1-airspeed-indicator.

use core::time::Duration;

use avionics_base::readings::{AirData, Message};
use avionics_base::step::{Rate, Tick};

/// How far the trend looks ahead, seconds.
const AHEAD_S: f64 = 6.0;
/// The time over which the acceleration is smoothed. Basis: assumed.
const OVER: Duration = Duration::from_secs(2);
/// The smallest trend that is one, knots. Basis: assumed.
const LEAST_KT: f64 = 1.0;

/// The trend of the airspeed that one display shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AirspeedTrend {
    rate: Rate,
    knots: Option<f64>,
}

impl AirspeedTrend {
    /// Nothing has been measured.
    pub(crate) const START: Self = Self {
        rate: Rate::new().smoothed(OVER),
        knots: None,
    };

    /// Goes on by a step to what the unit says whose airspeed the display shows. One that says nothing, and
    /// another one, let it begin anew.
    pub(crate) fn step(&mut self, tick: &Tick, air: Option<&Message<AirData>>) {
        let Some(air) = air else {
            *self = Self::START;
            return;
        };
        let speed = |air: AirData| air.airspeed.valid().map(|speed| speed.0);
        let rate = self.rate.step(tick, air, speed);
        self.knots = rate.map(|rate| rate * AHEAD_S);
    }

    /// How many knots faster the aircraft will be in six seconds. None while the airspeed stays, and while the
    /// acceleration is not known.
    pub(crate) fn knots(&self) -> Option<f64> {
        self.knots.filter(|knots| knots.abs() >= LEAST_KT)
    }
}

#[cfg(test)]
mod tests;
