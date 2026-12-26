// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The entry of a whole number.

/// What stands in the field for a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberEntry {
    /// The number that is there. Nothing has been entered.
    #[default]
    Present,
    /// What the crew has entered. None when every digit was taken back.
    Typed(Option<u32>),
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
    pub const fn number(self) -> Option<u32> {
        match self {
            Self::Present => None,
            Self::Typed(number) => number,
        }
    }
}

#[cfg(test)]
mod tests;
