// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude of the crew, and the alert when the aircraft comes down to it:
//! 02537-03a#s2-4-minimum-altitude-alerting.

/// By which height a minimum counts. The original also has one that is corrected for temperature and one
/// by radio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    /// There is no minimum.
    #[default]
    Off,
    /// By the altitude that the display shows.
    Baro,
}

/// What the crew has set for both flight displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Minimums {
    source: Source,
    feet: u16,
    /// How often the crew has set one.
    entries: u16,
}

impl Minimums {
    /// The highest minimum by pressure that can be set, feet.
    pub const MOST_FT: u16 = 16_000;

    /// Chooses the source. The altitude stays as it was.
    pub const fn choose(&mut self, source: Source) {
        self.source = source;
        self.entries = self.entries.wrapping_add(1);
    }

    /// Sets the altitude, or refuses one above [`Self::MOST_FT`] and says so. The source stays as it was.
    pub const fn set(&mut self, feet: u16) -> bool {
        let is_taken = feet <= Self::MOST_FT;
        if is_taken {
            self.feet = feet;
            self.entries = self.entries.wrapping_add(1);
        }
        is_taken
    }

    /// The source that is chosen.
    #[must_use]
    pub const fn source(&self) -> Source {
        self.source
    }

    /// The altitude in feet that was set last. It counts while there is a source.
    #[must_use]
    pub const fn feet(&self) -> u16 {
        self.feet
    }

    /// The minimum in use, if there is one.
    #[must_use]
    pub const fn in_use(&self) -> Option<Minimum> {
        match self.source {
            Source::Off => None,
            Source::Baro => Some(Minimum {
                feet: self.feet,
                entry: self.entries,
            }),
        }
    }
}

/// A minimum altitude in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Minimum {
    feet: u16,
    /// Tells one that was set again from the one before, also when it is as high.
    entry: u16,
}

impl Minimum {
    /// It in feet.
    #[must_use]
    pub const fn feet(&self) -> u16 {
        self.feet
    }
}

/// How a minimum altitude looks on a display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// There is no alert: the aircraft is far above it, or the alerts have not begun or are over.
    Plain,
    /// The aircraft is near it.
    Near,
    /// The aircraft has come down to it.
    Reached,
}

/// Before the aircraft has been this far above the minimum there is no alert, feet.
const BEGINS_FT: f64 = 150.0;
/// From here on it is near, feet above the minimum.
const NEAR_FT: f64 = 100.0;
/// After it was reached, a climb to here ends the alerts, feet above the minimum.
const ENDS_FT: f64 = 50.0;

/// How far the alerts of a minimum are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Progress {
    /// The aircraft has not been high enough above it yet.
    Before,
    /// It has, and has not come down to it.
    Above,
    Reached,
    /// It has climbed away again.
    Over,
}

/// The alert of one flight display. Each has its own altitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alert {
    minimum: Option<Minimum>,
    progress: Progress,
    is_near: bool,
}

impl Alert {
    /// An alert without a minimum.
    pub const START: Self = Self {
        minimum: None,
        progress: Progress::Before,
        is_near: false,
    };

    /// Goes on to the `minimum` in use and the altitude that the display shows, in feet. `on_ground` is `None`
    /// when no unit tells it.
    ///
    /// The alerts begin anew with a minimum that is set again and after a landing. Assumed: the original names
    /// only another approach and the power. Without an altitude all stays as it is, which is assumed too.
    pub fn step(
        &mut self,
        minimum: Option<Minimum>,
        altitude_ft: Option<f64>,
        on_ground: Option<bool>,
    ) {
        let on_ground = on_ground == Some(true);
        if self.minimum != minimum || on_ground {
            *self = Self {
                minimum,
                ..Self::START
            };
        }
        let (Some(minimum), Some(altitude), false) = (minimum, altitude_ft, on_ground) else {
            return;
        };
        let above = altitude - f64::from(minimum.feet);
        self.progress = match self.progress {
            Progress::Before if above >= BEGINS_FT => Progress::Above,
            Progress::Above if above <= 0.0 => Progress::Reached,
            Progress::Reached if above >= ENDS_FT => Progress::Over,
            same => same,
        };
        self.is_near = above <= NEAR_FT;
    }

    /// The minimum in feet and how it looks, if there is one.
    #[must_use]
    pub fn shown(&self) -> Option<(u16, Look)> {
        let look = match self.progress {
            Progress::Reached => Look::Reached,
            Progress::Above if self.is_near => Look::Near,
            _ => Look::Plain,
        };
        self.minimum.map(|minimum| (minimum.feet, look))
    }
}

#[cfg(test)]
mod tests;
