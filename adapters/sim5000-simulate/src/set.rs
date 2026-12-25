// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A set of these avionics that has power.

use std::cell::Cell;
use std::rc::Rc;

use avionics_base::step::{Events, Happening, Of};
use avionics_base::time::{STEP, Time};
use sim_avionics_bay::Signal;
use sim5000_avionics::screens::Display;
use tracing::{error, info};

use crate::Supply;
use crate::deck::{Deck, Running};
use crate::sensed::{Sensed, Sensors};

/// A set of these avionics that has power. A copy goes on from the same moment.
#[derive(Clone)]
pub struct Set {
    deck: Deck,
    sensors: Sensors,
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
    /// A set that has just got its power, in an aircraft that tells the signals `told` and has `left_supply`
    /// for the left flight display.
    pub(crate) fn switched_on(told: &[Signal], left_supply: Option<&Supply>) -> Self {
        Self {
            deck: Deck::default(),
            sensors: Sensors::among(told, left_supply),
            now: Time::START,
            shared: Rc::default(),
        }
    }

    pub(crate) const fn sensors(&self) -> &Sensors {
        &self.sensors
    }

    /// The instant of the step that begins now. When it does not follow the last step of this set or of a
    /// copy of it, the flight has been taken back, and the deck hears of it.
    ///
    /// The simulator does not say yet what time it is. It steps a set every period without leaving one out,
    /// so until it does the steps are counted. This is the only place that knows.
    pub(crate) fn next_instant(&mut self) -> Time {
        if self.shared.last.get() != self.now {
            let mut events = self.shared.events.take();
            let event = events.happen(self.now, Of::Deck, Happening::Rewind);
            self.shared.events.set(events);
            info!(at_us = self.now.micros(), "the flight was taken back");
            if let Err(why) = self.deck.hear(&event) {
                error!(%why, "the avionics did not hear that the flight was taken back");
            }
        }
        self.now = self.now.after(STEP);
        self.shared.last.set(self.now);
        self.now
    }

    /// Goes on by a step. After one that is refused the count of steps stands still, so the simulator makes
    /// the screens dark.
    pub(crate) fn go_on(&mut self, sensed: &Sensed) {
        if let Err(why) = self.deck.go_on(sensed) {
            error!(%why, "the avionics missed a step");
        }
    }

    /// The unit `which`, if it is there and has power.
    pub(crate) fn unit(&self, which: Display) -> Option<Running<'_>> {
        self.deck.unit(which)
    }
}

#[cfg(test)]
pub(crate) mod tests;
