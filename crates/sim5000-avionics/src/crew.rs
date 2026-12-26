// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew has selected for both flight displays, and the knobs with which it does so.

use avionics_base::readings::{Bearing, Feet};
use avionics_base::time::Time;
use avionics_systems::selected::{Clicks, SelectedAltitude, SelectedHeading, Stage};

use crate::flight::{self, AltitudeLook};

/// What a click of the knob for the altitude adds, feet: 02537-03a#s2-1-setting-the-selected-altitude.
const STEP_FT: i32 = 1_000;
/// What it adds while the knob is held down.
const FINE_STEP_FT: i32 = 100;
/// The lowest and the highest altitude that can be selected, feet: the range in which the original holds
/// one, 02537-03a#tab-7-4.
const RANGE_FT: [i32; 2] = [-1_000, 45_000];
/// How long the figures are there and how long they are gone while they flash. Assumed: the original does
/// not say how fast they do.
const HALF_FLASH_US: u64 = 500_000;

/// What the crew does at the knobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Turns the one for the selected heading by so many clicks of a degree, to the right above zero.
    TurnHeading(i8),
    /// Pushes it, which selects the present heading.
    TakeHeading,
    /// Turns the one for the selected altitude by so many clicks, up above zero.
    TurnAltitude {
        /// How many.
        clicks: i8,
        /// Whether it is held down meanwhile, for the small steps.
        held: bool,
    },
}

/// What the crew sees while it turns a knob.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Present {
    /// The present heading.
    pub heading: Option<Bearing>,
    /// The present altitude.
    pub altitude: Option<Feet>,
}

/// What the crew has selected. Both displays show it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Crew {
    heading: SelectedHeading,
    altitude: SelectedAltitude,
}

impl Crew {
    /// Does `act` while the crew sees what is `present`. Without a present heading a push of its knob changes
    /// nothing.
    pub fn act(&mut self, act: Act, present: &Present) {
        match act {
            Act::TurnHeading(clicks) => self.heading = self.heading.turned(clicks),
            Act::TakeHeading => {
                let taken = present.heading.and_then(SelectedHeading::next_to);
                self.heading = taken.unwrap_or(self.heading);
            }
            Act::TurnAltitude { clicks, held } => {
                let each_ft = if held { FINE_STEP_FT } else { STEP_FT };
                let clicks = Clicks { clicks, each_ft };
                self.altitude.turn(clicks, RANGE_FT, present.altitude);
            }
        }
    }

    /// Goes on to what is `present` at `now`, for the alerter of the selected altitude.
    pub fn step(&mut self, now: Time, present: &Present) {
        self.altitude.step(now, present.altitude);
    }

    /// The selected heading in whole degrees from 1 to 360.
    #[must_use]
    pub const fn heading_deg(&self) -> u16 {
        self.heading.degrees()
    }

    /// The selected altitude as the displays show it at `now`, if there is one.
    #[must_use]
    pub fn altitude(&self, now: Time) -> Option<flight::SelectedAltitude> {
        let gone = now.micros() % (2 * HALF_FLASH_US) >= HALF_FLASH_US;
        Some(flight::SelectedAltitude {
            feet: self.altitude.feet()?,
            look: match self.altitude.stage() {
                Stage::Far | Stage::Reached => AltitudeLook::Plain,
                Stage::Approaching => AltitudeLook::Approaching,
                Stage::Left => AltitudeLook::Left,
            },
            figures: !(self.altitude.flashes() && gone),
        })
    }
}

#[cfg(test)]
mod tests;
