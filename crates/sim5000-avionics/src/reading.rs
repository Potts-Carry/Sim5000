// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a unit measured, or why there is nothing to show.
//!
//! A display gets at a value only through [`Reading::valid`], so it cannot show one that is missing.

use core::ops::RangeInclusive;

/// Whether there is a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// There is one.
    Valid,
    /// The unit says nothing, or has not for some time.
    NoData,
    /// What the unit says cannot be true, or it reports a fault.
    Failed,
}

/// A value from a unit, with its [`State`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading<T>(Inner<T>);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Inner<T> {
    Valid(T),
    NoData,
    Failed,
}

impl<T: Copy> Reading<T> {
    /// Nothing came.
    pub const NO_DATA: Self = Self(Inner::NoData);
    /// The unit has failed.
    pub const FAILED: Self = Self(Inner::Failed);

    /// Whether there is a value, and if not, why.
    pub fn state(self) -> State {
        match self.0 {
            Inner::Valid(_) => State::Valid,
            Inner::NoData => State::NoData,
            Inner::Failed => State::Failed,
        }
    }

    /// The value, if there is one.
    pub fn valid(self) -> Option<T> {
        match self.0 {
            Inner::Valid(value) => Some(value),
            Inner::NoData | Inner::Failed => None,
        }
    }
}

impl Reading<f64> {
    /// `value` from a unit that can measure within `range`. Outside of it, or when it is not finite,
    /// the unit has failed. The value is not cut to the end of the range, which would show a wrong one.
    ///
    /// The range is that of the unit, never a limit of the aircraft: too fast is still a true airspeed.
    pub fn measured(value: f64, range: RangeInclusive<f64>) -> Self {
        if value.is_finite() && range.contains(&value) {
            Self(Inner::Valid(value))
        } else {
            Self::FAILED
        }
    }
}

#[cfg(test)]
mod tests;
