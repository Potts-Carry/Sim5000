// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units of this deck know, step by step.

use avionics_base::step::{Clock, Event, Gate, OtherNumber, StepError};
use avionics_base::time::Time;
use sim5000_avionics::crew::{Act, Crew, Side};
use sim5000_avionics::screens::Display;
use sim5000_avionics::unit::FlightUnit;

use crate::flight::{flight, present};
use crate::sensed::{Sensed, Sources};

/// The units of a set. They change in a step and nowhere else.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Deck {
    clock: Clock,
    gate: Gate,
    left: Place,
    right: Place,
    /// Both displays show the same. The controller of the autopilot, where the knobs are, has no supply here
    /// that is known, so it is kept while either display has power. Basis of that: assumed.
    crew: Crew,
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

impl Place {
    /// Takes a step at `now` with what the units of its side say.
    ///
    /// A unit without power forgets everything, and begins anew when the power is back.
    fn go_on(&mut self, now: Time, side: Side, sources: &Sources, crew: &Crew) {
        if sources.has_power {
            let unit = self.unit.get_or_insert(FlightUnit::START);
            unit.step(&flight(now, side, sources, crew));
            self.steps = self.steps.wrapping_add(1);
        } else {
            self.unit = None;
        }
    }
}

impl Deck {
    /// Goes on by one step to what is `sensed`, after the crew has done `acts`, the first of them first. A
    /// step that does not follow the last is refused, and all stays as it was.
    pub(crate) fn go_on(&mut self, sensed: &Sensed, acts: &[Act]) -> Result<(), StepError> {
        self.clock.tick(sensed.now)?;
        if sensed.left.has_power || sensed.right.has_power {
            let sides = [&sensed.left, &sensed.right];
            for act in acts {
                // Another altimeter setting shows another altitude to whoever turns the next knob.
                let seen = present(sensed.now, sides, &self.crew);
                self.crew.act(*act, &seen);
            }
            let seen = present(sensed.now, sides, &self.crew);
            self.crew.step(sensed.now, &seen);
        } else {
            self.crew = Crew::default();
        }
        self.left
            .go_on(sensed.now, Side::Left, &sensed.left, &self.crew);
        self.right
            .go_on(sensed.now, Side::Right, &sensed.right, &self.crew);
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
            Display::RightFlight => &self.right,
            Display::MultiFunction => return None,
        };
        let steps = place.steps;
        place.unit.as_ref().map(|unit| Running { unit, steps })
    }
}

#[cfg(test)]
mod tests;
