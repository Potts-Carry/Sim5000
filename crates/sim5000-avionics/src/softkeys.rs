// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The softkeys of the flight displays: which stand on each level, in which order.
//!
//! It is data only. Whether a softkey can be used now, what a press does, the bar for on and off, the
//! word that is chosen and the return after a time come from the shared core.
//!
//! The original gives places below the screen for the top levels and for the map in Full Mode, where
//! the softkeys stand from the first place on. For the other levels it gives only their order. It says
//! that each level below the top has [`BACK`], which therefore is not among the softkeys here; on the
//! level of the map it comes after them. In Split Mode the level of the radar has as many softkeys as
//! there are places, and the original does not say where `BACK` stands then.
//!
//! The levels of a display in reversion are not here.

mod full;
mod same;
mod split;

use crate::screens::Mode;

/// The softkey of every level below the top that leads one level up.
///
/// SYS-024.
pub const BACK: &str = "Back";

/// A level of softkeys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// The one that is there first.
    Top,
    /// The map of the flight display.
    Map,
    /// Where that map stands, and whether it does.
    MapLayout,
    /// What lies on the map in the compass.
    MapOverlays,
    /// More of that.
    MoreOverlays,
    /// The weather that comes by data link.
    DataLink,
    /// The flight display itself.
    Settings,
    /// What is drawn with the attitude.
    AttitudeOverlays,
    /// What is drawn in the synthetic view.
    SyntheticVision,
    /// The flight path marker.
    PathMarker,
    /// The reference angle of the flight path.
    PathAngle,
    /// Other settings of the flight display.
    OtherSettings,
    /// The form of the wind.
    Wind,
    /// The units of altitude and altimeter setting.
    AltitudeUnits,
    /// The sensors.
    Sensors,
    /// The gyro mode of the heading.
    HeadingMode,
    /// What the heading is set to.
    HeadingSync,
    /// The attitude and heading unit in use.
    AttitudeSource,
    /// The airborne radar.
    Radar,
    /// More of the radar.
    RadarFeatures,
}

/// A device that not every aircraft has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Device {
    /// An attitude and heading unit that can run as a gyro.
    GyroMode,
    /// The lightning detector.
    LightningDetector,
    /// The weather of the satellite radio.
    SatelliteRadioWeather,
    /// The satellite telephone, which also brings weather.
    SatelliteTelephone,
}

impl Device {
    /// Its name in the column `gear` of the requirements.
    pub fn name(self) -> &'static str {
        match self {
            Self::GyroMode => "attitude and heading unit with gyro mode",
            Self::LightningDetector => "lightning detector",
            Self::SatelliteRadioWeather => "satellite radio weather",
            Self::SatelliteTelephone => "satellite telephone",
        }
    }
}

/// What kind of softkey it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// It switches something, and its label has a bar for on and off.
    Switch,
    /// It takes the next of several words, which stands on its label.
    Choice {
        /// The requirement that names the words.
        row: &'static str,
        /// The words, in order; the first follows the last.
        words: &'static [&'static str],
    },
    /// It opens a level.
    Opens(Level),
    /// It does something else.
    Acts,
}

/// The device without which a softkey is not there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Needs {
    /// The requirement that says where the softkey stands.
    pub row: &'static str,
    /// The device.
    pub device: Device,
}

/// A softkey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Softkey {
    /// The words on its label. The reference angle that follows `FPA` is not among them.
    pub label: &'static str,
    /// Its kind.
    pub kind: Kind,
    /// The device that it needs, or `None` if it is always there.
    pub needs: Option<Needs>,
    /// Whether its place is that of the softkey before it in the list. One of the two is there; the
    /// source of the weather decides which.
    pub shares: bool,
}

impl Softkey {
    const fn new(label: &'static str, kind: Kind) -> Self {
        Self {
            label,
            kind,
            needs: None,
            shares: false,
        }
    }

    const fn acts(label: &'static str) -> Self {
        Self::new(label, Kind::Acts)
    }

    const fn switch(label: &'static str) -> Self {
        Self::new(label, Kind::Switch)
    }

    const fn opens(label: &'static str, level: Level) -> Self {
        Self::new(label, Kind::Opens(level))
    }

    const fn choice(
        label: &'static str,
        row: &'static str,
        words: &'static [&'static str],
    ) -> Self {
        Self::new(label, Kind::Choice { row, words })
    }

    const fn with(self, device: Device, row: &'static str) -> Self {
        Self {
            needs: Some(Needs { row, device }),
            ..self
        }
    }

    const fn at_the_same_place(self) -> Self {
        Self {
            shares: true,
            ..self
        }
    }
}

/// The softkeys of one level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    /// The requirement that lists the softkeys, but not those of them that need a device.
    pub row: &'static str,
    /// The mode of the flight display.
    pub mode: Mode,
    /// The level.
    pub level: Level,
    /// The softkeys in the order of the original, without [`BACK`].
    pub keys: &'static [Softkey],
    /// The device without which the level is not there, or `None` if it always is.
    pub needs: Option<Device>,
}

impl Page {
    const fn new(row: &'static str, mode: Mode, level: Level, keys: &'static [Softkey]) -> Self {
        Self {
            row,
            mode,
            level,
            keys,
            needs: None,
        }
    }

    const fn with(self, device: Device) -> Self {
        Self {
            needs: Some(device),
            ..self
        }
    }

    /// How many places its softkeys take when every device is there, without [`BACK`].
    pub fn places(&self) -> usize {
        self.keys.iter().filter(|key| !key.shares).count()
    }
}

/// How many softkeys fit below the instruments of a flight display in `mode`, or `None` if the
/// original does not say it.
///
/// SYS-016.
pub const fn places(mode: Mode) -> Option<usize> {
    match mode {
        Mode::Full => Some(12),
        Mode::Split => Some(7),
        Mode::Half | Mode::Reversion => None,
    }
}

/// Every level of both modes.
pub fn pages() -> impl Iterator<Item = &'static Page> {
    full::PAGES.iter().chain(&split::PAGES)
}

/// The softkeys on `level` in `mode`, or `None` if the mode has no such level.
pub fn page(mode: Mode, level: Level) -> Option<&'static Page> {
    pages().find(|page| page.mode == mode && page.level == level)
}
