// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The entry with the right knobs below a controller: 02537-03a, section 1.2.

/// One of the two right knobs, which stand on one axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Knob {
    /// The outer one, which goes from place to place.
    Large,
    /// The inner one, which changes what stands there.
    Small,
}

/// The places of an entry that the right knobs fill, from the left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Places<const N: usize> {
    digits: [Option<u8>; N],
    at: usize,
}

impl<const N: usize> Places<N> {
    pub(super) const fn new(digits: [Option<u8>; N], at: usize) -> Self {
        Self { digits, at }
    }

    /// The places of what is there already after the first `clicks` of the large knob, which bring the cursor
    /// to the first digit whichever way they go: 02537-03a, section 4.4.
    pub(super) fn begun(digits: [Option<u8>; N], clicks: i8, room: usize) -> Self {
        let more = clicks.saturating_sub(1).max(0);
        Self::new(digits, 0).turned(Knob::Large, more, (0, room))
    }

    /// The digits. Those that are still missing are none, and none of them stands before one that is there.
    #[must_use]
    pub const fn digits(&self) -> [Option<u8>; N] {
        self.digits
    }

    /// The place that the small knob changes.
    #[must_use]
    pub const fn at(&self) -> usize {
        self.at
    }

    /// After so many `clicks` of `knob`, to the right above zero, in a field with `room` for so many digits
    /// from 0 to `last`.
    pub(super) fn turned(mut self, knob: Knob, clicks: i8, (last, room): (u8, usize)) -> Self {
        match knob {
            Knob::Large => {
                let there = self.digits.iter().take_while(|digit| digit.is_some());
                let end = there.count().min(room.saturating_sub(1));
                let to = self.at.saturating_add_signed(isize::from(clicks));
                self.at = to.min(end);
            }
            Knob::Small => {
                if let Some(place) = self.digits.get_mut(self.at) {
                    // An empty place begins with 0 to the right and with the last digit to the left.
                    let before = if clicks > 0 { -1 } else { 0 };
                    let from = place.map_or(before, i16::from);
                    let to = from.saturating_add(i16::from(clicks));
                    let ring = i16::from(last).saturating_add(1);
                    *place = u8::try_from(to.rem_euclid(ring)).ok();
                }
            }
        }
        self
    }
}

#[cfg(test)]
mod tests;
