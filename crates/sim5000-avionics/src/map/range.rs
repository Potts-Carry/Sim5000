// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The ranges of a map: 02537-03a#s5-2-map-range.

/// What can be chosen, the shortest first: this list is the only place that knows them. The original says how
/// many there are and which are the first and the last, and names most of the others in its tables. The rest
/// of them is assumed.
const ALL: [Range; 28] = [
    Range::Feet(250),
    Range::Feet(400), // assumed
    Range::Feet(500), // assumed
    Range::Feet(750),
    Range::Feet(1000),  // assumed
    Range::Miles(0.25), // assumed
    Range::Miles(0.4),  // assumed
    Range::Miles(0.5),  // assumed
    Range::Miles(0.75),
    Range::Miles(1.0),
    Range::Miles(1.5),
    Range::Miles(2.5),
    Range::Miles(4.0),
    Range::Miles(5.0),
    Range::Miles(7.5),
    Range::Miles(10.0),
    Range::Miles(15.0),
    Range::Miles(25.0),
    Range::Miles(40.0),
    Range::Miles(50.0),
    Range::Miles(75.0),
    Range::Miles(100.0),
    Range::Miles(150.0),
    Range::Miles(250.0),
    Range::Miles(400.0),
    Range::Miles(500.0),
    Range::Miles(750.0), // assumed
    Range::Miles(1000.0),
];

/// How far it is from the aircraft to the range ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Range {
    /// So many feet.
    Feet(u16),
    /// So many nautical miles.
    Miles(f32),
}

impl Range {
    /// The one of a display that has just got its power. The original does not say which: basis assumed.
    pub const START: Self = Self::Miles(15.0);

    /// Every one, the shortest first.
    pub fn all() -> impl DoubleEndedIterator<Item = Self> {
        ALL.into_iter()
    }

    /// The one that is so many `clicks` further, or nearer below zero. Past either end it stays there.
    #[must_use]
    pub fn turned(self, clicks: i8) -> Self {
        let far = usize::from(clicks.unsigned_abs());
        let is_from = |range: &Self| *range == self;
        let further = Self::all().skip_while(|range| !is_from(range));
        let nearer = Self::all().rev().skip_while(|range| !is_from(range));
        let last = if clicks < 0 {
            nearer.take(far.saturating_add(1)).last()
        } else {
            further.take(far.saturating_add(1)).last()
        };
        last.unwrap_or(self)
    }
}

#[cfg(test)]
mod tests;
