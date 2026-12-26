// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a flight display is told about the flight.
//!
//! Every value comes from a unit of the aircraft or from the crew. Whoever fills it in takes sensor
//! data only: the display has no other way to the flight, and none to the truth of a simulator.

use core::fmt;

use avionics_base::readings::AltimeterSetting;

use crate::minimums::Minimum;
use crate::reading::Reading;
use crate::speed_bugs::SpeedBugs;
use crate::units::Notice;

/// What a flight display is told about the flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    /// Pitch in degrees, nose up above zero.
    pub pitch_deg: Reading<f64>,
    /// Bank in degrees, to the right above zero.
    pub bank_deg: Reading<f64>,
    /// Specific force to the right along the wings, in g. It is zero in a coordinated turn.
    pub side_force_g: Reading<f64>,
    /// Indicated airspeed in knots.
    pub airspeed_kt: Reading<f64>,
    /// Mach number.
    pub mach: Reading<f64>,
    /// Altitude in feet, worked out with [`Self::setting`].
    pub altitude_ft: Reading<f64>,
    /// Vertical speed in feet a minute, a climb above zero.
    pub vertical_speed_fpm: Reading<f64>,
    /// Heading in degrees, against the north that the compass shows.
    pub heading_deg: Reading<f64>,
    /// Track over the ground in degrees, against the same north.
    pub track_deg: Reading<f64>,
    /// Rate of turn in degrees a second, to the right above zero.
    pub turn_rate_deg_s: Reading<f64>,
    /// The heading that the crew has selected, in whole degrees from 1 to 360, against the north that the
    /// compass shows, if it is known.
    pub selected_heading_deg: Option<u16>,
    /// The altitude that the crew has selected, if there is one.
    pub selected_altitude: Option<SelectedAltitude>,
    /// The takeoff and landing speeds of the crew.
    pub speed_bugs: SpeedBugs,
    /// The minimum altitude of the crew, if there is one.
    pub minimum: Option<Minimum>,
    /// Whether the aircraft is on the ground, if a unit tells it.
    pub on_ground: Option<bool>,
    /// The altimeter setting of the crew, if it is known.
    pub setting: Option<Setting>,
    /// One that is prepared while standard pressure is set. It does not act yet.
    pub prepared_setting: Option<Setting>,
    /// Whether the two flight displays have different altimeter settings.
    pub settings_differ: bool,
    /// True airspeed in knots.
    pub true_airspeed_kt: Reading<f64>,
    /// Speed over the ground in knots.
    pub ground_speed_kt: Reading<f64>,
    /// How much warmer the air outside is than in the standard atmosphere, in degrees Celsius.
    pub above_standard_c: Reading<f64>,
    /// Coordinated universal time, in seconds since midnight.
    pub utc_s: Reading<f64>,
    /// What the timer of the crew has counted, in whole seconds.
    pub timer_s: u32,
    /// What there is to say of units that are not the usual ones, from the first line on.
    pub notices: [Option<Notice>; 3],
    /// Whether the sign for a new system message is there now. It comes and goes.
    pub message_sign: bool,
}

impl Flight {
    /// Nothing is known yet.
    pub const UNKNOWN: Self = Self {
        pitch_deg: Reading::NO_DATA,
        bank_deg: Reading::NO_DATA,
        side_force_g: Reading::NO_DATA,
        airspeed_kt: Reading::NO_DATA,
        mach: Reading::NO_DATA,
        altitude_ft: Reading::NO_DATA,
        vertical_speed_fpm: Reading::NO_DATA,
        heading_deg: Reading::NO_DATA,
        track_deg: Reading::NO_DATA,
        turn_rate_deg_s: Reading::NO_DATA,
        selected_heading_deg: None,
        selected_altitude: None,
        speed_bugs: SpeedBugs::NONE,
        minimum: None,
        on_ground: None,
        setting: None,
        prepared_setting: None,
        settings_differ: false,
        true_airspeed_kt: Reading::NO_DATA,
        ground_speed_kt: Reading::NO_DATA,
        above_standard_c: Reading::NO_DATA,
        utc_s: Reading::NO_DATA,
        timer_s: 0,
        notices: [None; 3],
        message_sign: false,
    };
}

/// The altitude that the crew has selected, as the display shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectedAltitude {
    /// It in feet.
    pub feet: i32,
    /// How its box looks.
    pub look: AltitudeLook,
    /// Whether the figures are there now. While they flash they come and go.
    pub figures: bool,
}

/// How the box of the selected altitude looks: 02537-03a#s2-4-altitude-alerting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AltitudeLook {
    /// Cyan on black: the aircraft is there, or far away.
    Plain,
    /// Black on cyan: it comes near.
    Approaching,
    /// Black on amber: it was there and has left again.
    Left,
}

/// The altimeter setting that the crew chose. It prints as the display shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    /// Standard pressure.
    Standard,
    /// Hundredths of an inch of mercury.
    Inches(u16),
    /// Whole hectopascals.
    Hectopascals(u16),
}

impl From<AltimeterSetting> for Setting {
    fn from(setting: AltimeterSetting) -> Self {
        match setting {
            AltimeterSetting::Standard => Self::Standard,
            AltimeterSetting::InchesOfMercury { hundredths } => Self::Inches(hundredths),
            AltimeterSetting::Hectopascals { whole } => Self::Hectopascals(whole),
        }
    }
}

impl fmt::Display for Setting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Standard => f.write_str("STD BARO"),
            Self::Inches(hundredths) => {
                let (whole, rest) = (hundredths / 100, hundredths % 100);
                write!(f, "{whole}.{rest:02}IN")
            }
            Self::Hectopascals(whole) => write!(f, "{whole}HPA"),
        }
    }
}

#[cfg(test)]
mod tests;
