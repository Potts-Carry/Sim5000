// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the pane 'Navigation Map' knows of the aircraft: 02537-03a#s5-2-map-orientation and
//! #s5-12-dead-reckoning-navigation. The ground is not here yet.

use crate::reading::Reading;

mod range;

pub use range::Range;

/// What the top of the map is aligned to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Orientation {
    /// The heading.
    #[default]
    Heading,
    /// The track over the ground.
    Track,
    /// True north.
    North,
}

impl Orientation {
    /// Every one, as the window with them has them from above: 02537-03a#fig-5-8.
    pub const ALL: [Self; 3] = [Self::Heading, Self::Track, Self::North];
}

/// How the position of the aircraft is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    /// It is not.
    Unknown,
    /// The satellites have given one, and since they are gone it goes on by airspeed and heading.
    Reckoned,
    /// The satellites give it.
    Measured,
}

/// What the units say at an instant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Told {
    /// Whether the satellites give a position.
    pub has_position: bool,
    /// Heading in degrees from magnetic north.
    pub heading_deg: Reading<f64>,
    /// Track over the ground in degrees from magnetic north.
    pub track_deg: Reading<f64>,
    /// How many degrees magnetic north is east of true north.
    pub east_deg: Reading<f64>,
    /// Indicated airspeed in knots.
    pub airspeed_kt: Reading<f64>,
}

/// The map. Angles are in degrees, clockwise, and may go beyond a whole turn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Map {
    /// What the crew wants at the top.
    pub orientation: Orientation,
    /// From the aircraft to the range ring.
    pub range: Range,
    position: Position,
    told: Told,
}

impl Told {
    /// No unit has said anything.
    pub const NOTHING: Self = Self {
        has_position: false,
        heading_deg: Reading::NO_DATA,
        track_deg: Reading::NO_DATA,
        east_deg: Reading::NO_DATA,
        airspeed_kt: Reading::NO_DATA,
    };
}

impl Map {
    /// The map of a display that has just got its power.
    pub const START: Self = Self {
        orientation: Orientation::Heading,
        range: Range::START,
        position: Position::Unknown,
        told: Told::NOTHING,
    };

    /// Goes on to what the units have `told`. Without the satellites the last position goes on only while there
    /// are airspeed and heading; once it is lost, only the satellites give another.
    pub fn step(&mut self, told: Told) {
        let reckons = told.airspeed_kt.valid().and(told.heading_deg.valid());
        self.position = match (told.has_position, self.position, reckons) {
            (true, ..) => Position::Measured,
            (false, Position::Measured | Position::Reckoned, Some(_)) => Position::Reckoned,
            _ => Position::Unknown,
        };
        self.told = told;
    }

    /// How the position is known.
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// What the top is aligned to now. It is north while there is no value for what the crew wants.
    #[must_use]
    pub fn top(&self) -> Orientation {
        match self.at_top() {
            Some(_) => self.orientation,
            None => Orientation::North,
        }
    }

    /// The heading or the track at the top, from magnetic north. None while north is there.
    #[must_use]
    pub fn at_top(&self) -> Option<f64> {
        match self.orientation {
            Orientation::Heading => self.told.heading_deg.valid(),
            Orientation::Track => self.told.track_deg.valid(),
            Orientation::North => None,
        }
    }

    /// Where true north is, from the top. None while it is not known.
    #[must_use]
    pub fn north(&self) -> Option<f64> {
        match self.at_top() {
            Some(top) => Some(-(top + self.told.east_deg.valid()?)),
            None => Some(0.0),
        }
    }

    /// Where the nose of the aircraft points, from the top. None while it is not known.
    #[must_use]
    pub fn nose(&self) -> Option<f64> {
        let heading = self.told.heading_deg.valid()?;
        match self.at_top() {
            Some(top) => Some(heading - top),
            None => Some(heading + self.told.east_deg.valid()?),
        }
    }
}

#[cfg(test)]
mod tests;
