// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whether the position by satellite is good enough to fly by, and what a display says of it:
//! 02537-03a#s1-3-annunciations and #tab-2-5.

use core::time::Duration;

use avionics_base::time::Time;

/// How long a display says that the position is good again.
const RESTORED_FOR: Duration = Duration::from_secs(5);

/// What a display has to say of the position by satellite. While all is well it says nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Integrity {
    /// The position is missing or not good enough.
    Lost,
    /// It has just become good again.
    Restored,
}

/// What one display has known of the position by satellite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Watch {
    /// There has been no good one yet.
    Never,
    /// It is good.
    Good,
    /// It was good and is not any more.
    Lost,
    /// It is good again since then.
    Restored(Time),
}

impl Watch {
    /// Goes on to `now`, when the position is good or not.
    ///
    /// The first good one after the power came is not called restored. Assumed: the original does not say it.
    pub(crate) fn step(&mut self, now: Time, is_good: bool) {
        *self = match (*self, is_good) {
            (Self::Never, false) => Self::Never,
            (_, false) => Self::Lost,
            (Self::Lost, true) => Self::Restored(now),
            (Self::Restored(at), true) if now.since(at).is_some_and(|it| it < RESTORED_FOR) => {
                Self::Restored(at)
            }
            (_, true) => Self::Good,
        };
    }

    /// What there is to say now.
    pub(crate) const fn shown(self) -> Option<Integrity> {
        match self {
            Self::Never | Self::Lost => Some(Integrity::Lost),
            Self::Good => None,
            Self::Restored(_) => Some(Integrity::Restored),
        }
    }
}

#[cfg(test)]
mod tests;
