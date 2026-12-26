// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the simulator tells a set, and the only file here that sees it.
//!
//! The simulator's readings also hold how the aircraft really moves, for standby instruments that bring
//! errors of their own, and the world around it. Neither is taken.

use avionics_base::time::{STEP, Time};
use sim_avionics_bay::{
    InstalledAvionics, PanelKey, Readings, RoutePoint, ServoDemand, Signal, Wanted,
};
use sim_core::{TICKS_PER_SECOND, TickSpan};

use crate::Supply;
use crate::set::Set;

/// What a set reads of the signals that its aircraft tells by name.
#[derive(Debug, Clone)]
pub(crate) struct Sensors {
    wanted: Wanted,
    /// From which voltage on the left flight display works, where its supply is known.
    left_least_v: Option<f64>,
}

/// What the deck takes of the readings of one step, in the units they come in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sensed {
    /// The instant of the step.
    pub(crate) now: Time,
    /// Whether the left flight display has power.
    pub(crate) left_has_power: bool,
    /// The rotation from the axes of the aircraft, forward, right and down, to magnetic north, east and
    /// down: a quaternion, its real part first.
    pub(crate) to_level: [f64; 4],
    /// The turning about these axes, radians a second.
    pub(crate) rates_rad_s: [f64; 3],
    /// What the accelerometers feel along these axes, metres a second squared.
    pub(crate) force_m_s2: Option<[f64; 3]>,
    /// The pressure at the static port, pascals.
    pub(crate) static_pa: Option<f64>,
}

impl Sensors {
    /// Finds what a set reads among the signals `told` in its aircraft: the voltage of `left_supply`.
    pub(crate) fn among(told: &[Signal], left_supply: Option<&Supply>) -> Self {
        let volts = left_supply.map(|supply| Signal::quantity(&supply.signal, "V"));
        Self {
            wanted: Wanted::among(told, volts.into_iter().collect()),
            left_least_v: left_supply.map(|supply| supply.least_v),
        }
    }

    /// Whether the left flight display has power, by the values of the signals.
    ///
    /// Where no supply is named, or the aircraft does not tell its voltage, nothing is known of it, and the
    /// display has power for as long as the set is switched on. The simulator warns of every signal that is
    /// wanted and not told. Where the voltage is told and has no value now, its sensor has no power,
    /// nor has the display.
    pub(crate) fn left_has_power(&self, values: &[Option<f64>]) -> bool {
        let Some(least_v) = self
            .left_least_v
            .filter(|_| self.wanted.untold().is_empty())
        else {
            return true;
        };
        let volts = self.wanted.read(values, 0);
        volts.is_some_and(|volts| volts >= least_v)
    }

    /// Takes what the deck needs of `readings`.
    ///
    /// The indicated airspeed is left: it is worked out as if air could not be compressed, which is too low
    /// at the speeds of this aircraft. The vertical speed needs the instants of the pressures, which do not
    /// come yet.
    fn sensed(&self, now: Time, readings: &Readings<'_>) -> Sensed {
        let turned = readings.attitude;
        Sensed {
            now,
            left_has_power: self.left_has_power(readings.signals),
            to_level: [turned.w, turned.x, turned.y, turned.z],
            rates_rad_s: readings.rates_body_rad_s.to_array(),
            force_m_s2: readings.specific_force_m_s2.map(|force| force.to_array()),
            static_pa: readings.air.and_then(|air| air.static_pa),
        }
    }
}

/// There is no route, no autopilot and no knob yet. A set says so, and leaves the controls to the pilot.
impl InstalledAvionics for Set {
    fn period(&self) -> TickSpan {
        let millis = u64::try_from(STEP.as_millis()).unwrap_or(u64::MAX);
        TickSpan::from_ticks((TICKS_PER_SECOND / 1_000).saturating_mul(millis))
    }

    fn step(&mut self, readings: &Readings<'_>) -> ServoDemand {
        let now = self.next_instant();
        let sensed = self.sensors().sensed(now, readings);
        self.go_on(&sensed);
        ServoDemand::default()
    }

    fn copy(&self) -> Box<dyn InstalledAvionics> {
        Box::new(self.clone())
    }

    fn route(&self) -> Vec<RoutePoint> {
        Vec::new()
    }

    fn offer_route(&mut self, _points: &[RoutePoint]) {}

    fn active_point(&self) -> Option<usize> {
        None
    }

    fn take_autopilot(&mut self) {}

    fn press(&mut self, _key: PanelKey) {}

    fn wanted_signals(&self) -> Vec<Signal> {
        self.sensors().wanted.signals().to_vec()
    }
}

#[cfg(test)]
mod tests;
