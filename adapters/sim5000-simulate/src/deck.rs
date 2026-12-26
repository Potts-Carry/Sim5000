// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units of this deck know, step by step.

use avionics_base::readings::{Bearing, State};
use avionics_base::step::{Clock, Event, Gate, OtherNumber, StepError};
use avionics_base::time::Time;
use avionics_systems::selected::SelectedHeading;
use sim5000_avionics::screens::Display;
use sim5000_avionics::unit::FlightUnit;

use crate::flight::flight;
use crate::sensed::{Sensed, Sources};

/// The units of a set. They change in a step and nowhere else.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Deck {
    clock: Clock,
    gate: Gate,
    left: Place,
    right: Place,
    /// Both displays show the same one. The controller of the autopilot, where its knob is, has no supply
    /// here that is known, so it is kept while either display has power. Basis of that: assumed.
    heading: SelectedHeading,
}

/// What the crew does at the knobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Act {
    /// Turns the one for the selected heading by so many clicks of a degree, to the right above zero.
    TurnHeading(i8),
    /// Pushes it, which selects the present heading.
    TakeHeading,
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
    fn go_on(&mut self, now: Time, sources: &Sources, selected: SelectedHeading) {
        if sources.has_power {
            let unit = self.unit.get_or_insert(FlightUnit::START);
            unit.step(&flight(now, sources, selected));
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
            for act in acts {
                self.act(*act, sensed);
            }
        } else {
            self.heading = SelectedHeading::default();
        }
        self.left.go_on(sensed.now, &sensed.left, self.heading);
        self.right.go_on(sensed.now, &sensed.right, self.heading);
        Ok(())
    }

    /// Without a present heading a push changes nothing.
    fn act(&mut self, act: Act, sensed: &Sensed) {
        self.heading = match act {
            Act::TurnHeading(clicks) => self.heading.turned(clicks),
            Act::TakeHeading => present(sensed)
                .and_then(SelectedHeading::next_to)
                .unwrap_or(self.heading),
        };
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

/// The present heading: that of the left side, or of the right one when the left has none. Basis: assumed;
/// the original has one knob for both displays and does not say whose heading it takes.
fn present(sensed: &Sensed) -> Option<Bearing> {
    let of = |sources: &Sources| {
        let heading = sources.heading?.read_at(sensed.now).magnetic;
        // That of a unit which tests itself is made up.
        heading.valid().filter(|_| heading.state() == State::Valid)
    };
    of(&sensed.left).or_else(|| of(&sensed.right))
}

#[cfg(test)]
mod tests;
