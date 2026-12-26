// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When the system messages begin.
//!
//! Units that have just got their power say nothing for a while, and a satellite receiver has no fix for
//! longer still. That is no fault, so nothing is told of it. The guide does not say how the original does
//! this: all of it is assumed.

use core::time::Duration;

use avionics_base::time::Time;

use super::Health;
use crate::reading::State;

/// The messages wait for a unit that says nothing for no longer than this. A receiver that has to search for
/// its satellites has a fix by then. Assumed.
const LONGEST: Duration = Duration::from_secs(60);

/// Whether the units have had their time to begin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Start {
    /// Nothing has been looked at yet.
    #[default]
    Before,
    /// Some unit has said nothing since this instant, the first that was looked at.
    Since(Time),
    /// It is over, and does not come again.
    Over,
}

impl Start {
    /// Looks at how the units of the left and of the right side do at `now`. Returns whether what they lack
    /// is told from now on.
    ///
    /// The first time that every unit has spoken ends the start. A unit that says that it has failed has
    /// spoken, and a receiver has when it gives a fix.
    pub fn is_over(&mut self, now: Time, units: &[Health; 2]) -> bool {
        let have_spoken = units.iter().all(|unit| {
            unit.air != State::NoData && unit.attitude != State::NoData && unit.receiver_gives
        });
        *self = match *self {
            Self::Over => Self::Over,
            _ if have_spoken => Self::Over,
            Self::Before => Self::Since(now),
            Self::Since(first) if now.since(first).is_some_and(|gone| gone >= LONGEST) => {
                Self::Over
            }
            Self::Since(first) => Self::Since(first),
        };
        *self == Self::Over
    }
}

#[cfg(test)]
mod tests;
