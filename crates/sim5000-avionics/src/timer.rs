// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The timer that a flight display shows and that a touchscreen controller works.

use core::time::Duration;

use avionics_base::step::Tick;
use avionics_systems::timers::{CrewTimer, TimerCommand};

pub use avionics_systems::timers::Counts;

/// The timer of a flight display: 02537-03a#s1-6-timer. A new one stands at zero and counts up.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Timer {
    crew: CrewTimer,
    counts: Counts,
}

impl TimerFace {
    /// Its time in two digits each of hours, minutes and seconds. None from a hundred hours on: there is no room.
    #[must_use]
    pub fn digits(self) -> Option<[u8; 6]> {
        let (hours, minutes) = (self.seconds / 3_600, self.seconds / 60 % 60);
        let parts = [hours, minutes, self.seconds % 60];
        let mut digits = parts.into_iter().flat_map(|part| [part / 10, part % 10]);
        let digits = [(); 6].map(|()| digits.next().unwrap_or_default() as u8);
        (hours < 100).then_some(digits)
    }
}

/// What a timer shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimerFace {
    /// The time in whole seconds. What is gone of the present one does not show, whichever way it counts.
    pub seconds: u32,
    /// The way that the crew chose.
    pub counts: Counts,
    /// It is running.
    pub runs: bool,
}

impl Timer {
    /// Goes on by a step.
    pub fn step(&mut self, tick: &Tick) {
        // That it has run out is seen in the time, which goes up again. The guide has no more for this timer.
        self.crew.step(tick);
    }

    /// Starts it where it stands, or stops it there.
    pub fn start_or_stop(&mut self) {
        self.crew.command(if self.crew.shown().runs {
            TimerCommand::Stop
        } else {
            TimerCommand::Start
        });
    }

    /// Stops it and puts it back: to the time it was given if it still counts down, else to zero.
    pub fn reset(&mut self) {
        self.crew.command(match self.counts {
            // One that was turned round while it ran has begun at another time than zero.
            Counts::Up => TimerCommand::Set {
                from: Duration::ZERO,
                counts: Counts::Up,
            },
            Counts::Down => TimerCommand::Reset,
        });
    }

    /// Has it count the way that the crew chooses, from the time that it shows. Whether it runs stays.
    pub fn count(&mut self, counts: Counts) {
        if counts == self.counts {
            return;
        }
        self.counts = counts;
        let shown = self.crew.shown();
        let from = shown.time;
        self.crew.command(TimerCommand::Set { from, counts });
        if shown.runs {
            self.crew.command(TimerCommand::Start);
        }
    }

    /// Gives it a time in seconds, from which it counts the way that is chosen. It stands until it is started.
    pub fn give(&mut self, seconds: u32) {
        self.crew.command(TimerCommand::Set {
            from: Duration::from_secs(u64::from(seconds)),
            counts: self.counts,
        });
    }

    /// What it shows.
    #[must_use]
    pub fn face(&self) -> TimerFace {
        let shown = self.crew.shown();
        TimerFace {
            seconds: u32::try_from(shown.time.as_secs()).unwrap_or(u32::MAX),
            counts: self.counts,
            runs: shown.runs,
        }
    }
}

#[cfg(test)]
mod tests;
