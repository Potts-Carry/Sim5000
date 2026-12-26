// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From which side's units each flight display takes its values: 02537-03a#s2-5-reversionary-sensor-annunciations.
//!
//! A display begins with the units of its own side. The crew changes the unit for the air data and that for
//! attitude and heading by hand. The satellite receiver is chosen by itself, and only by whether it gives
//! anything: the original takes the better of two that work, and nothing here says which one that is.

use core::fmt;

use crate::crew::Side;

/// A kind of units that both sides have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The one for attitude and heading.
    Attitude,
    /// The air data computer.
    Air,
    /// The satellite receiver.
    Receiver,
}

/// The side of the unit that a display takes, of each kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sides {
    /// For attitude and heading.
    pub attitude: Side,
    /// For the air data.
    pub air: Side,
    /// For the values of the satellites.
    pub receiver: Side,
}

impl Sides {
    /// Those of the display's own `side`.
    #[must_use]
    pub const fn of(side: Side) -> Self {
        Self {
            attitude: side,
            air: side,
            receiver: side,
        }
    }

    /// The three kinds in the order in which the original names them on the display; that the receiver comes
    /// last is assumed.
    const fn all(self) -> [(Kind, Side); 3] {
        [
            (Kind::Attitude, self.attitude),
            (Kind::Air, self.air),
            (Kind::Receiver, self.receiver),
        ]
    }
}

/// What the crew has chosen by hand for the two displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    left: Sides,
    right: Sides,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            left: Sides::of(Side::Left),
            right: Sides::of(Side::Right),
        }
    }
}

impl Choice {
    /// Has the display of `side` take its air data from the unit of `unit`.
    pub(crate) fn take_air(&mut self, side: Side, unit: Side) {
        self.of(side).air = unit;
    }

    /// The same for attitude and heading.
    pub(crate) fn take_attitude(&mut self, side: Side, unit: Side) {
        self.of(side).attitude = unit;
    }

    const fn of(&mut self, side: Side) -> &mut Sides {
        match side {
            Side::Left => &mut self.left,
            Side::Right => &mut self.right,
        }
    }

    /// What the left and the right display take while the left and the right receiver give something, or not.
    /// With one alone both take that one.
    #[must_use]
    pub const fn units(&self, receivers_give: [bool; 2]) -> [Sides; 2] {
        let [left, right] = match receivers_give {
            [true, false] => [Side::Left; 2],
            [false, true] => [Side::Left, Side::Right],
            _ => [Side::Left, Side::Right],
        };
        [
            Sides {
                receiver: left,
                ..self.left
            },
            Sides {
                receiver: right,
                ..self.right
            },
        ]
    }
}

/// What a display says of a unit that is not the usual one. It prints as the original has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// Both displays take the unit of this side.
    Both(Kind, Side),
    /// This display takes that of the other side, and the other display does not take it.
    Using(Kind, Side),
}

impl fmt::Display for Notice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (words, kind, side) = match self {
            Self::Both(kind, side) => ("BOTH ON", kind, side),
            Self::Using(kind, side) => ("USING", kind, side),
        };
        let kind = match kind {
            Kind::Attitude => "AHRS",
            Kind::Air => "ADC",
            Kind::Receiver => "GPS",
        };
        let number = match side {
            Side::Left => 1,
            Side::Right => 2,
        };
        write!(f, "{words} {kind}{number}")
    }
}

/// What the display of `side` says when it takes `own`, and the other display `other`, or nothing while that
/// has no power. That each display names only its own change is assumed, where the two do not share a unit.
#[must_use]
pub fn notices(side: Side, own: Sides, other: Option<Sides>) -> [Option<Notice>; 3] {
    let others = other.map(|units| units.all().map(|(_, unit)| Some(unit)));
    let mut others = others.unwrap_or_default().into_iter();
    own.all().map(|(kind, unit)| {
        if others.next().flatten() == Some(unit) {
            Some(Notice::Both(kind, unit))
        } else {
            (unit != side).then_some(Notice::Using(kind, unit))
        }
    })
}

#[cfg(test)]
mod tests;
