// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The entry of a time in hours, minutes and seconds.

use super::places::{Knob, Places};

/// So many digits has a time: two for each of the hours, the minutes and the seconds.
pub const TIME_DIGITS: usize = 6;

/// What stands in the field for a time. The digits come in from the right: 02537-03a#fig-4-122.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimeEntry {
    /// The time that is there. Nothing has been entered.
    #[default]
    Present,
    /// Digits of the crew.
    Typed {
        /// The digits from the left, with zeros where none has come yet.
        digits: [u8; TIME_DIGITS],
        /// So many of them, from the right, are the crew's.
        count: usize,
    },
    /// Digits that the crew has entered with the right knobs, which begin with the first one.
    Turned(Places<TIME_DIGITS>),
}

impl TimeEntry {
    /// With `digit` entered. The first one takes the place of what stood there, and one that has no room changes
    /// nothing.
    #[must_use]
    pub fn with(self, digit: u8) -> Self {
        let (mut digits, count) = self.typed();
        if count == TIME_DIGITS {
            return self;
        }
        digits.rotate_left(1);
        let [.., last] = &mut digits;
        *last = digit;
        let count = count.saturating_add(1);
        Self::Typed { digits, count }
    }

    /// Without its last digit. Of a time that the crew has not typed nothing stays.
    #[must_use]
    pub fn without_last(self) -> Self {
        let (mut digits, count) = self.typed();
        let [.., last] = &mut digits;
        *last = 0;
        digits.rotate_right(1);
        let count = count.saturating_sub(1);
        Self::Typed { digits, count }
    }

    fn typed(self) -> ([u8; TIME_DIGITS], usize) {
        match self {
            Self::Present => ([0; TIME_DIGITS], 0),
            Self::Typed { digits, count } => (digits, count),
            Self::Turned(places) => {
                let digits = places.digits().map(Option::unwrap_or_default);
                let count = digits.iter().skip_while(|digit| **digit == 0).count();
                (digits, count)
            }
        }
    }

    /// After so many `clicks` of `knob` in the field where the `present` time stands. The large one begins with
    /// that time, and the small one takes its place, with zeros behind it.
    #[must_use]
    pub fn turned(self, knob: Knob, clicks: i8, present: Option<[u8; TIME_DIGITS]>) -> Self {
        let last = TIME_DIGITS.saturating_sub(1);
        let places = match self {
            Self::Present if knob == Knob::Large => {
                let digits = present.unwrap_or_default().map(Some);
                return Self::Turned(Places::begun(digits, clicks, TIME_DIGITS));
            }
            Self::Present => Places::new([Some(0); TIME_DIGITS], 0),
            Self::Typed { digits, .. } => Places::new(digits.map(Some), last),
            Self::Turned(places) => places,
        };
        Self::Turned(places.turned(knob, clicks, (9, TIME_DIGITS)))
    }

    /// The new time in seconds. None while nothing has been entered, or with more than 59 minutes or seconds.
    #[must_use]
    pub fn seconds(self) -> Option<u32> {
        if self == Self::Present {
            return None;
        }
        let (digits, _) = self.typed();
        let [a, b, c, d, e, f] = digits.map(u32::from);
        let two = |first: u32, last| first.saturating_mul(10).saturating_add(last);
        let [hours, minutes, seconds] = [two(a, b), two(c, d), two(e, f)];
        let is_time = minutes < 60 && seconds < 60;
        let whole = two(hours, 0).saturating_mul(6).saturating_add(minutes);
        is_time.then_some(whole.saturating_mul(60).saturating_add(seconds))
    }
}

#[cfg(test)]
mod tests;
