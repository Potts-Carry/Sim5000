// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The speeds of takeoff and landing that the crew sets, and which of them have a bug on the airspeed tape:
//! 02537-03a#s2-1-airspeed-indicator, #tab-2-1.

/// A speed that can have a bug.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speed {
    /// V1.
    Decision,
    /// VR.
    Rotation,
    /// V2.
    Safety,
    /// Venr.
    EnRoute,
    /// VREF.
    Reference,
    /// VAPP.
    Approach,
}

impl Speed {
    /// The part of the flight that it belongs to.
    #[must_use]
    pub const fn phase(self) -> Phase {
        match self {
            Self::Decision | Self::Rotation | Self::Safety | Self::EnRoute => Phase::Takeoff,
            Self::Reference | Self::Approach => Phase::Landing,
        }
    }

    /// What its bug says.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Decision => "1",
            Self::Rotation => "R",
            Self::Safety => "2",
            Self::EnRoute => "ENR",
            Self::Reference => "RF",
            Self::Approach => "AP",
        }
    }
}

/// A part of the flight with speeds of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The takeoff.
    Takeoff,
    /// The landing.
    Landing,
}

impl Phase {
    /// Its speeds, in the order of the original.
    #[must_use]
    pub const fn speeds(self) -> &'static [Speed] {
        match self {
            Self::Takeoff => &[
                Speed::Decision,
                Speed::Rotation,
                Speed::Safety,
                Speed::EnRoute,
            ],
            Self::Landing => &[Speed::Reference, Speed::Approach],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bug {
    speed: Speed,
    knots: Option<u16>,
    is_on: bool,
}

impl Bug {
    const fn of(speed: Speed) -> Self {
        Self {
            speed,
            knots: None,
            is_on: false,
        }
    }
}

/// What the crew has set for both flight displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeedBugs {
    bugs: [Bug; 6],
}

impl Default for SpeedBugs {
    fn default() -> Self {
        Self::NONE
    }
}

/// Above this airspeed the takeoff bugs go, knots.
const TAKEOFF_ENDS_KT: f64 = 200.0;

impl SpeedBugs {
    /// The highest speed that can be set, knots. Assumed: the pointer of the tape has no figures above it.
    pub const MOST_KT: u16 = 999;

    /// No speed has a value, and no bug is on.
    pub const NONE: Self = Self {
        bugs: [
            Bug::of(Speed::Decision),
            Bug::of(Speed::Rotation),
            Bug::of(Speed::Safety),
            Bug::of(Speed::EnRoute),
            Bug::of(Speed::Reference),
            Bug::of(Speed::Approach),
        ],
    };

    /// Sets the value of a speed, or refuses one above [`Self::MOST_KT`] and says so. Its bug stays on or off.
    ///
    /// VR cannot be below V1, nor V2 below VR: each gets the lowest value that it can have, also when the crew
    /// enters less.
    pub fn set(&mut self, speed: Speed, knots: u16) -> bool {
        if knots > Self::MOST_KT {
            return false;
        }
        for bug in &mut self.bugs {
            if bug.speed == speed {
                bug.knots = Some(knots);
            }
        }
        let mut least = None;
        for bug in &mut self.bugs {
            if matches!(bug.speed, Speed::Decision | Speed::Rotation | Speed::Safety) {
                // One without a value is lower than any.
                bug.knots = bug.knots.max(least);
                least = bug.knots;
            }
        }
        true
    }

    /// The value of a speed in knots, if it has one.
    #[must_use]
    pub fn value(&self, speed: Speed) -> Option<u16> {
        let mut bugs = self.bugs.iter();
        bugs.find(|bug| bug.speed == speed)?.knots
    }

    /// Whether the bug of a speed is on.
    #[must_use]
    pub fn is_on(&self, speed: Speed) -> bool {
        self.on().any(|(on, _)| on == speed)
    }

    /// Puts the bug of a speed on or off. One without a value stays off.
    pub fn switch(&mut self, speed: Speed, on: bool) {
        self.switch_where(|one| one == speed, on);
    }

    /// Puts every bug of a part of the flight on or off. Those without a value stay off.
    pub fn switch_all(&mut self, phase: Phase, on: bool) {
        self.switch_where(|one| one.phase() == phase, on);
    }

    fn switch_where(&mut self, is_meant: impl Fn(Speed) -> bool, on: bool) {
        for bug in &mut self.bugs {
            if is_meant(bug.speed) {
                bug.is_on = on && bug.knots.is_some();
            }
        }
    }

    /// Takes every value away and puts every bug off.
    pub const fn restore(&mut self) {
        *self = Self::NONE;
    }

    /// Goes on to the airspeed that a display shows, in knots.
    pub fn step(&mut self, airspeed_kt: Option<f64>) {
        if airspeed_kt.is_some_and(|airspeed| airspeed > TAKEOFF_ENDS_KT) {
            self.switch_all(Phase::Takeoff, false);
        }
    }

    /// The bugs that are on and their speeds in knots, in the order of the original.
    pub fn on(&self) -> impl Iterator<Item = (Speed, u16)> + '_ {
        let on = self.bugs.iter().filter(|bug| bug.is_on);
        on.filter_map(|bug| Some((bug.speed, bug.knots?)))
    }
}

#[cfg(test)]
mod tests;
