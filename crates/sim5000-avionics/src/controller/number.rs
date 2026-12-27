// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The entry of a whole number.

use super::places::{Knob, Places};

/// No number has more digits.
const MOST: usize = 5;

/// What stands in the field for a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberEntry {
    /// The number that is there. Nothing has been entered.
    #[default]
    Present,
    /// What the crew has entered. None when every digit was taken back.
    Typed(Option<u32>),
    /// What the crew has entered with the right knobs.
    Turned(Places<MOST>),
}

impl NumberEntry {
    /// With `digit` entered in a field with room for so many `places`. The first one takes the place of what
    /// stood there, and one that has no room changes nothing.
    #[must_use]
    pub fn with(self, digit: u8, places: u32) -> Self {
        let before = self.number().unwrap_or_default();
        let number = before.saturating_mul(10).saturating_add(u32::from(digit));
        if number < 10_u32.saturating_pow(places) {
            Self::Typed(Some(number))
        } else {
            self
        }
    }

    /// Without its last digit. Of a number that the crew has not typed nothing stays.
    #[must_use]
    pub fn without_last(self) -> Self {
        let left = self.number().map(|number| number / 10);
        Self::Typed(left.filter(|left| *left > 0))
    }

    /// The number that the crew has entered.
    #[must_use]
    pub fn number(self) -> Option<u32> {
        match self {
            Self::Present => None,
            Self::Typed(number) => number,
            Self::Turned(places) => {
                let digits = places.digits().into_iter().flatten().map(u32::from);
                digits.fold(None, |number: Option<u32>, digit| {
                    let before = number.unwrap_or_default().saturating_mul(10);
                    Some(before.saturating_add(digit))
                })
            }
        }
    }

    /// After so many `clicks` of `knob` in a field with room for so many `places`, where the `present` number
    /// stands. The large one begins with that number, and the small one takes its place.
    #[must_use]
    pub fn turned(self, knob: Knob, clicks: i8, places: u32, present: Option<u16>) -> Self {
        let room = usize::try_from(places).unwrap_or(MOST).min(MOST);
        if self == Self::Present && knob == Knob::Large {
            let digits = Self::Typed(present.map(u32::from)).places().digits();
            return Self::Turned(Places::begun(digits, clicks, room));
        }
        Self::Turned(self.places().turned(knob, clicks, (9, room)))
    }

    /// Its digits, at the last of them.
    fn places(self) -> Places<MOST> {
        if let Self::Turned(places) = self {
            return places;
        }
        let mut digits = [None; MOST];
        let mut count = 0_usize;
        let mut rest = self.number();
        for _ in 0..MOST {
            let Some(number) = rest else {
                break;
            };
            digits.rotate_right(1);
            let [first, ..] = &mut digits;
            *first = u8::try_from(number % 10).ok();
            count = count.saturating_add(1);
            rest = (number >= 10).then_some(number / 10);
        }
        Places::new(digits, count.saturating_sub(1))
    }
}

#[cfg(test)]
mod tests;
