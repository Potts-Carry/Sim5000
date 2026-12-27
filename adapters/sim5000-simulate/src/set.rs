// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A set of these avionics that has power.

use std::cell::Cell;
use std::rc::Rc;

use avionics_base::step::{Events, Happening, Of};
use avionics_base::time::Time;
use sim_avionics_bay::Signal;
use sim5000_avionics::controller::Controller;
use sim5000_avionics::crew::{Act, Side};
use sim5000_avionics::multi_function::MultiFunction;
use sim5000_avionics::unit::FlightUnit;
use tracing::{error, info};

use crate::Supply;
use crate::deck::{Deck, Running};
use crate::sensed::{Sensed, Sensors};

/// So many things that the crew does count in one step, and the rest is lost. Basis: assumed.
const MOST_ACTS: usize = 64;

/// A set of these avionics that has power. A copy goes on from the same moment.
#[derive(Clone)]
pub struct Set {
    deck: Deck,
    sensors: Sensors,
    /// What the crew has done since the last step.
    acts: Vec<Act>,
    /// The instant of its last step.
    now: Time,
    shared: Rc<Shared>,
}

/// What a set and all copies of it have in common. A flight that is taken back does not take it back.
#[derive(Default)]
struct Shared {
    /// The instant of the last step that any of them took.
    last: Cell<Time>,
    events: Cell<Events>,
}

impl Set {
    /// A set that has just got its power, in an aircraft that tells the signals `told` and has `supplies`
    /// for the left and the right flight display, for the multi-function display and for the left and the
    /// right controller.
    pub(crate) fn switched_on(told: &[Signal], supplies: [Option<&Supply>; 5]) -> Self {
        Self {
            deck: Deck::default(),
            sensors: Sensors::among(told, supplies),
            acts: Vec::new(),
            now: Time::START,
            shared: Rc::default(),
        }
    }

    pub(crate) const fn sensors(&self) -> &Sensors {
        &self.sensors
    }

    pub(crate) const fn sensors_mut(&mut self) -> &mut Sensors {
        &mut self.sensors
    }

    /// Does `act` with the next step.
    pub(crate) fn act(&mut self, act: Act) {
        if self.acts.len() < MOST_ACTS {
            self.acts.push(act);
        }
    }

    /// Begins the step at `now`, by the clock of the flight. When the last step of this set is not the last
    /// that it or a copy of it took, the flight has been taken back, and the deck hears of it.
    pub(crate) fn begin(&mut self, now: Time) {
        if self.shared.last.get() != self.now {
            let mut events = self.shared.events.take();
            let event = events.happen(self.now, Of::Deck, Happening::Rewind);
            self.shared.events.set(events);
            info!(at_us = self.now.micros(), "the flight was taken back");
            if let Err(why) = self.deck.hear(&event) {
                error!(%why, "the avionics did not hear that the flight was taken back");
            }
        }
        self.now = now;
        self.shared.last.set(now);
    }

    /// Goes on by a step. After one that is refused the count of steps stands still, so the simulator makes
    /// the screens dark.
    pub(crate) fn go_on(&mut self, sensed: &Sensed) {
        let acts = std::mem::take(&mut self.acts);
        let asked = match self.deck.go_on(sensed, &acts) {
            Ok(asked) => asked,
            Err(why) => {
                error!(%why, "the avionics missed a step");
                return;
            }
        };
        for squawk in &asked {
            if let Err(why) = self.sensors.squawk(squawk) {
                error!(%why, "the transponder was not asked");
            }
        }
    }

    /// The flight display of this `side`, if it has power.
    pub(crate) fn flight_display(&self, side: Side) -> Option<Running<'_, FlightUnit>> {
        self.deck.flight_display(side)
    }

    /// The multi-function display, if it has power.
    pub(crate) fn multi_function(&self) -> Option<Running<'_, MultiFunction>> {
        self.deck.multi_function()
    }

    /// The touchscreen controller of this `side`, if it has power.
    pub(crate) fn controller(&self, side: Side) -> Option<Running<'_, Controller>> {
        self.deck.controller(side)
    }
}

#[cfg(test)]
pub(crate) mod tests;
