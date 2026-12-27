// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The entry of a transponder code: 02537-03a#fig-4-60.

use core::time::Duration;

use avionics_base::time::Time;
use avionics_base::transponder::Code;

use super::places::{Knob, Places};

/// So many digits has a code.
pub const DIGITS: usize = 4;
/// The highest digit of a code.
const LAST_DIGIT: u8 = 7;
/// A whole code counts so long after its last digit, without 'Enter': SYS-176.
const COUNTS_AFTER: Duration = Duration::from_millis(1_500);

/// What stands in the field for the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodeEntry {
    /// The code that the transponder has. Nothing has been entered.
    #[default]
    Present,
    /// The code for flight under visual rules, which waits for 'Enter'.
    Visual,
    /// Digits of the crew.
    Typed {
        /// The digits, the first one first. Those that are still missing are none.
        digits: [Option<u8>; DIGITS],
        /// When the last of them came, once all are there. None also when they wait for 'Enter'.
        whole_since: Option<Time>,
    },
    /// Digits that the crew has entered with the right knobs. They wait for 'Enter': nobody can tell whether
    /// the knob stands on the last digit already.
    Turned(Places<DIGITS>),
}

impl CodeEntry {
    /// With `digit` entered at `now`. The first one takes the place of what stood there, and one that has no
    /// room changes nothing.
    #[must_use]
    pub fn with(self, digit: u8, now: Time) -> Self {
        let mut digits = self.typed();
        let Some(free) = digits.iter_mut().find(|place| place.is_none()) else {
            return self;
        };
        *free = Some(digit);
        Self::Typed {
            digits,
            whole_since: digits.iter().all(Option::is_some).then_some(now),
        }
    }

    /// Without its last digit. Of a code that the crew has not typed nothing stays.
    #[must_use]
    pub fn without_last(self) -> Self {
        let mut digits = self.typed();
        if let Some(last) = digits.iter_mut().rev().find(|place| place.is_some()) {
            *last = None;
        }
        Self::Typed {
            digits,
            whole_since: None,
        }
    }

    fn typed(self) -> [Option<u8>; DIGITS] {
        match self {
            Self::Present | Self::Visual => [None; DIGITS],
            Self::Typed { digits, .. } => digits,
            Self::Turned(places) => places.digits(),
        }
    }

    /// The new code, once it is whole.
    #[must_use]
    pub fn code(self) -> Option<Code> {
        match self {
            Self::Present => None,
            Self::Visual => Some(Code::VISUAL),
            Self::Typed { .. } | Self::Turned(_) => match self.typed() {
                [Some(a), Some(b), Some(c), Some(d)] => Code::from_digits([a, b, c, d]),
                _ => None,
            },
        }
    }

    /// After so many `clicks` of `knob` in the field where the `present` code stands. The large one begins with the
    /// code that is seen, and the small one takes its place.
    #[must_use]
    pub fn turned(self, knob: Knob, clicks: i8, present: Option<Code>) -> Self {
        let places = match self {
            Self::Present | Self::Visual if knob == Knob::Large => {
                let seen = self.code().or(present);
                let digits = seen.map_or([None; DIGITS], |code| code.digits().map(Some));
                return Self::Turned(Places::begun(digits, clicks, DIGITS));
            }
            Self::Turned(places) => places,
            _ => {
                let digits = self.typed();
                let count = digits.iter().flatten().count();
                Places::new(digits, count.min(DIGITS.saturating_sub(1)))
            }
        };
        Self::Turned(places.turned(knob, clicks, (LAST_DIGIT, DIGITS)))
    }

    /// The same entry, which from now on counts only with 'Enter'.
    #[must_use]
    pub const fn waiting(self) -> Self {
        match self {
            Self::Typed { digits, .. } => Self::Typed {
                digits,
                whole_since: None,
            },
            other => other,
        }
    }

    /// Whether it counts at `now` without 'Enter'.
    #[must_use]
    pub fn counts_at(self, now: Time) -> bool {
        let Self::Typed { whole_since, .. } = self else {
            return false;
        };
        let since = whole_since.and_then(|whole| now.since(whole));
        since.is_some_and(|since| since >= COUNTS_AFTER)
    }
}

#[cfg(test)]
mod tests;
