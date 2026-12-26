// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The system messages: 02537-03a#appendix-a-system-message-annunciations and #appendix-a-system-messages.
//!
//! Only those that the units of this deck can tell. A satellite receiver that says nothing does not say why,
//! so no message calls one failed; and the original has none for an attitude unit that has failed.

mod start;

use core::{fmt, mem};

use avionics_base::time::Time;

use crate::crew::{Side, flash_is_dark};
use crate::reading::State;

pub use start::Start;

/// What an attitude unit lacks of the satellite receivers.
///
/// That the receiver of its own side is its first path and the other one its backup is assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lack {
    /// Its own receiver gives nothing, the other one does.
    OnBackup,
    /// The other one gives nothing, its own does.
    NoBackup,
    /// Neither gives anything.
    Nothing,
}

/// A system message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The air data unit of this side has failed.
    AirData(Side),
    /// The attitude unit of this side lacks satellites.
    Satellites(Side, Lack),
    /// The attitude unit of this side gets no airspeed.
    Airspeed(Side),
}

/// How the units of a side do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health {
    /// Whether the air data unit gives an altitude, which it does at any speed.
    pub air: State,
    /// Whether the attitude unit gives an attitude.
    pub attitude: State,
    /// Whether the satellite receiver gives a fix.
    pub receiver_gives: bool,
}

/// How many messages there are.
const ALL: usize = 10;

impl Message {
    /// Every one. That of several that come at once the first stands lowest in the list is assumed.
    const EACH: [Self; ALL] = [
        Self::Satellites(Side::Right, Lack::NoBackup),
        Self::Satellites(Side::Left, Lack::NoBackup),
        Self::Satellites(Side::Right, Lack::OnBackup),
        Self::Satellites(Side::Left, Lack::OnBackup),
        Self::Satellites(Side::Right, Lack::Nothing),
        Self::Satellites(Side::Left, Lack::Nothing),
        Self::Airspeed(Side::Right),
        Self::Airspeed(Side::Left),
        Self::AirData(Side::Right),
        Self::AirData(Side::Left),
    ];

    /// Whether it is so, by how the units of the left and of the right side do. An attitude unit that does
    /// not work lacks nothing.
    fn is_true(self, [left, right]: &[Health; 2]) -> bool {
        let of = |side| match side {
            Side::Left => (left, right),
            Side::Right => (right, left),
        };
        match self {
            Self::AirData(side) => of(side).0.air == State::Failed,
            Self::Airspeed(side) => {
                let own = of(side).0;
                own.attitude == State::Valid && own.air != State::Valid
            }
            Self::Satellites(side, lack) => {
                let (own, other) = of(side);
                let lacks = match (own.receiver_gives, other.receiver_gives) {
                    (true, true) => None,
                    (false, true) => Some(Lack::OnBackup),
                    (true, false) => Some(Lack::NoBackup),
                    (false, false) => Some(Lack::Nothing),
                };
                own.attitude == State::Valid && lacks == Some(lack)
            }
        }
    }

    /// Its first line.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::AirData(Side::Left) => "ADC1 SERVICE",
            Self::AirData(Side::Right) => "ADC2 SERVICE",
            Self::Satellites(Side::Left, _) => "AHRS1 GPS",
            Self::Satellites(Side::Right, _) => "AHRS2 GPS",
            Self::Airspeed(Side::Left) => "AHRS1 TAS",
            Self::Airspeed(Side::Right) => "AHRS2 TAS",
        }
    }
}

/// The line below the title.
impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (unit, side, what) = match self {
            Self::AirData(side) => ("ADC", side, "needs service."),
            Self::Satellites(side, Lack::OnBackup) => ("AHRS", side, "using backup GPS source."),
            Self::Satellites(side, Lack::NoBackup) => {
                ("AHRS", side, "not receiving backup GPS information.")
            }
            Self::Satellites(side, Lack::Nothing) => {
                ("AHRS", side, "not receiving any GPS information.")
            }
            Self::Airspeed(side) => ("AHRS", side, "not receiving airspeed."),
        };
        let number = match side {
            Side::Left => 1,
            Side::Right => 2,
        };
        write!(f, "{unit}{number} {what}")
    }
}

/// A message that has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Told {
    /// Which one.
    pub message: Message,
    /// Whether it is still so. Such a one stands in a cyan box.
    pub is_active: bool,
    /// Whether the crew has not looked at the messages since it came.
    pub is_new: bool,
}

/// The messages that have come, each once. That one which is no longer so stays in the list, and that it is
/// new and stands above the others when it comes again, is assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Messages {
    /// The newest first.
    told: [Option<Told>; ALL],
}

impl Messages {
    /// Goes on by a step in which the units of the left and of the right side do as `units` says.
    pub fn step(&mut self, units: &[Health; 2]) {
        for message in Message::EACH {
            let is_true = message.is_true(units);
            let was_active = self
                .list()
                .any(|told| told.message == message && told.is_active);
            if is_true && !was_active {
                self.put_first(message);
            }
        }
        for told in self.told.iter_mut().flatten() {
            told.is_active = told.message.is_true(units);
        }
    }

    fn put_first(&mut self, message: Message) {
        let mut next = Some(Told {
            message,
            is_active: true,
            is_new: true,
        });
        // Each goes one down, as far as the place that the same message had, or the first empty one.
        for place in &mut self.told {
            next = mem::replace(place, next).filter(|told| told.message != message);
            if next.is_none() {
                break;
            }
        }
    }

    /// The crew looks at the messages: it has touched `MSG` on either touchscreen controller.
    pub fn look(&mut self) {
        for told in self.told.iter_mut().flatten() {
            told.is_new = false;
        }
    }

    /// Those that have come, the newest first.
    pub fn list(&self) -> impl Iterator<Item = &Told> {
        self.told.iter().flatten()
    }

    /// How many of them are still so.
    #[must_use]
    pub fn active(&self) -> usize {
        self.list().filter(|told| told.is_active).count()
    }

    /// Whether the sign `MSG` is there at `now`. While there is a new message it comes and goes.
    #[must_use]
    pub fn sign(&self, now: Time) -> bool {
        self.list().any(|told| told.is_new) && !flash_is_dark(now)
    }
}

#[cfg(test)]
mod tests;
