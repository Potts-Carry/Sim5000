// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew has selected for the flight displays, and the knobs and keys with which it does so.

use avionics_base::readings::{AltimeterSetting, Bearing, Feet, PressureUnit};
use avionics_base::time::Time;
use avionics_systems::selected::{SelectedAltitude, SelectedHeading, Stage};

use crate::altitude_knob;
use crate::controller::{Button, Knob};
use crate::flight::{self, AltitudeLook};
use crate::units::Choice;

/// How long the figures are there and how long they are gone while they flash. Assumed: the original does
/// not say how fast they do.
const HALF_FLASH_US: u64 = 500_000;

/// Whether what flashes is gone at `now`. All of it flashes together.
pub(crate) const fn flash_is_dark(now: Time) -> bool {
    now.micros() % (2 * HALF_FLASH_US) >= HALF_FLASH_US
}

/// A side of the cockpit. Each has a knob for the altimeter setting of its display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The pilot's.
    Left,
    /// The copilot's.
    Right,
}

impl Side {
    /// Both, from left to right.
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];

    /// What belongs to this side, of what the left and the right one have.
    #[must_use]
    pub fn of<T>(self, [left, right]: [T; 2]) -> T {
        match self {
            Self::Left => left,
            Self::Right => right,
        }
    }
}

/// What the crew does at the knobs, the softkeys and the touchscreen controllers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Turns the one for the selected heading by so many clicks of a degree, to the right above zero.
    TurnHeading(i8),
    /// Pushes it, which selects the present heading.
    TakeHeading,
    /// Turns the one for the selected altitude by so many clicks, up above zero.
    TurnAltitude {
        /// How many.
        clicks: i8,
        /// Whether it is held down meanwhile, for the small steps.
        held: bool,
    },
    /// Turns the one for the altimeter setting of a side by so many clicks, up above zero.
    TurnSetting(Side, i8),
    /// Pushes it, which sets what is prepared, or else standard pressure.
    PushSetting(Side),
    /// Says whether both displays have one altimeter setting.
    SyncSettings(bool),
    /// Has the display of the first side take its air data from the unit of the second.
    TakeAir(Side, Side),
    /// The same for attitude and heading.
    TakeAttitude(Side, Side),
    /// Turns a right knob below the controller of a side by so many clicks, to the right above zero.
    TurnEntry(Side, Knob, i8),
    /// Turns the joystick below the controller of a side by so many clicks, to the right above zero.
    TurnJoystick(Side, i8),
    /// Touches a button on the controller of a side.
    Touch(Side, Button),
}

/// The altimeter setting of a display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Altimeter {
    set: AltimeterSetting,
    /// Only while standard pressure is set.
    prepared: Option<AltimeterSetting>,
}

impl Altimeter {
    /// How a display begins. Assumed: the original does not say what it has when it is switched on.
    const START: Self = Self {
        set: AltimeterSetting::Standard,
        prepared: None,
    };

    /// While standard pressure is set a turn prepares another setting, which does not act yet.
    fn turn(&mut self, clicks: i8) {
        // The softkeys that choose hectopascals are not there yet.
        let unit = PressureUnit::Inches;
        if self.set == AltimeterSetting::Standard {
            let from = self.prepared.unwrap_or(self.set);
            self.prepared = Some(from.turned(clicks, unit));
        } else {
            self.set = self.set.turned(clicks, unit);
        }
    }

    fn push(&mut self) {
        *self = Self {
            set: self.prepared.unwrap_or(AltimeterSetting::Standard),
            prepared: None,
        };
    }
}

/// What the crew sees while it turns a knob.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Present {
    /// The present heading.
    pub heading: Option<Bearing>,
    /// The present altitude.
    pub altitude: Option<Feet>,
    /// The minimum altitude in use, feet.
    pub minimum_ft: Option<u16>,
}

/// What the crew has selected.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crew {
    heading: SelectedHeading,
    altitude: SelectedAltitude,
    left: Altimeter,
    right: Altimeter,
    /// Both have the setting of whichever was changed last.
    synced: bool,
    units: Choice,
}

impl Default for Crew {
    /// Nothing is selected. Assumed: both displays have one altimeter setting until the crew parts them.
    fn default() -> Self {
        Self {
            heading: SelectedHeading::default(),
            altitude: SelectedAltitude::default(),
            left: Altimeter::START,
            right: Altimeter::START,
            synced: true,
            units: Choice::default(),
        }
    }
}

impl Crew {
    /// Does `act` while the crew sees what is `present`. Without a present heading a push of its knob changes
    /// nothing.
    pub fn act(&mut self, act: Act, present: &Present) {
        match act {
            Act::TurnHeading(clicks) => self.heading = self.heading.turned(clicks),
            Act::TakeHeading => {
                let taken = present.heading.and_then(SelectedHeading::next_to);
                self.heading = taken.unwrap_or(self.heading);
            }
            Act::TurnAltitude { clicks, held } => {
                let (altitude, minimum) = (present.altitude, present.minimum_ft);
                altitude_knob::turn(&mut self.altitude, clicks, held, altitude, minimum);
            }
            Act::TurnSetting(side, clicks) => self.set(side, |altimeter| altimeter.turn(clicks)),
            Act::PushSetting(side) => self.set(side, Altimeter::push),
            Act::SyncSettings(synced) => {
                self.synced = synced;
                // Assumed: the right one takes that of the left, as when a controller fails.
                self.set(Side::Left, |_| {});
            }
            Act::TakeAir(side, unit) => self.units.take_air(side, unit),
            Act::TakeAttitude(side, unit) => self.units.take_attitude(side, unit),
            // They change what the controller shows, and nothing here.
            Act::Touch(..) | Act::TurnEntry(..) | Act::TurnJoystick(..) => {}
        }
    }

    /// Changes the altimeter of `side`, and with it the other one while they are to be the same.
    fn set(&mut self, side: Side, change: impl FnOnce(&mut Altimeter)) {
        let (one, other) = match side {
            Side::Left => (&mut self.left, &mut self.right),
            Side::Right => (&mut self.right, &mut self.left),
        };
        change(one);
        if self.synced {
            *other = *one;
        }
    }

    const fn altimeter(&self, side: Side) -> &Altimeter {
        match side {
            Side::Left => &self.left,
            Side::Right => &self.right,
        }
    }

    /// The altimeter setting with which the display of `side` works.
    #[must_use]
    pub const fn setting(&self, side: Side) -> AltimeterSetting {
        self.altimeter(side).set
    }

    /// The one that is prepared there while standard pressure is set.
    #[must_use]
    pub const fn prepared(&self, side: Side) -> Option<AltimeterSetting> {
        self.altimeter(side).prepared
    }

    /// From which side's units the crew has the displays take their values.
    #[must_use]
    pub const fn units(&self) -> &Choice {
        &self.units
    }

    /// Whether the two displays work with different ones.
    #[must_use]
    pub fn settings_differ(&self) -> bool {
        self.left.set != self.right.set
    }

    /// Goes on to what is `present` at `now`, for the alerter of the selected altitude.
    pub fn step(&mut self, now: Time, present: &Present) {
        self.altitude.step(now, present.altitude);
    }

    /// The selected heading in whole degrees from 1 to 360.
    #[must_use]
    pub const fn heading_deg(&self) -> u16 {
        self.heading.degrees()
    }

    /// The selected altitude as the displays show it at `now`, if there is one.
    #[must_use]
    pub fn altitude(&self, now: Time) -> Option<flight::SelectedAltitude> {
        Some(flight::SelectedAltitude {
            feet: self.altitude.feet()?,
            look: match self.altitude.stage() {
                Stage::Far | Stage::Reached => AltitudeLook::Plain,
                Stage::Approaching => AltitudeLook::Approaching,
                Stage::Left => AltitudeLook::Left,
            },
            figures: !(self.altitude.flashes() && flash_is_dark(now)),
        })
    }
}

#[cfg(test)]
mod tests;
