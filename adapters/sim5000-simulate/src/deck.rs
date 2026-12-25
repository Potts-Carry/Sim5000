// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units of this deck know, step by step.

use avionics_base::step::{Clock, Event, Gate, OtherNumber, StepError};
use sim5000_avionics::screens::Display;
use sim5000_avionics::unit::FlightUnit;

use crate::flight::flight;
use crate::sensed::Sensed;

/// The units of a set. They change in a step and nowhere else.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Deck {
    clock: Clock,
    gate: Gate,
    left: Place,
}

/// Where a display unit is built in.
#[derive(Debug, Clone, PartialEq, Default)]
struct Place {
    /// None without power.
    unit: Option<FlightUnit>,
    /// How many steps the units in this place have taken. It goes on when one gets its power back, so a
    /// count that stands still always means that nothing works there.
    steps: u64,
}

/// A display unit that has power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Running<'a> {
    /// What it knows.
    pub(crate) unit: &'a FlightUnit,
    /// How many steps it has taken.
    pub(crate) steps: u64,
}

impl Deck {
    /// Goes on by one step to what is `sensed`. One that does not follow the last is refused, and all stays
    /// as it was.
    ///
    /// A unit without power forgets everything, and begins anew when the power is back.
    pub(crate) fn go_on(&mut self, sensed: &Sensed) -> Result<(), StepError> {
        self.clock.tick(sensed.now)?;
        if sensed.left_has_power {
            let unit = self.left.unit.get_or_insert(FlightUnit::START);
            unit.step(&flight(sensed));
            self.left.steps = self.left.steps.wrapping_add(1);
        } else {
            self.left.unit = None;
        }
        Ok(())
    }

    /// Hears of an event. What was measured before it is no longer taken.
    pub(crate) fn hear(&mut self, event: &Event) -> Result<(), OtherNumber> {
        self.gate.hear(event)
    }

    /// The unit `which`, if it is there and has power.
    pub(crate) fn unit(&self, which: Display) -> Option<Running<'_>> {
        let place = match which {
            Display::LeftFlight => &self.left,
            Display::MultiFunction | Display::RightFlight => return None,
        };
        let steps = place.steps;
        place.unit.as_ref().map(|unit| Running { unit, steps })
    }
}

#[cfg(test)]
mod tests;
