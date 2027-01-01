// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The two touchscreen controllers: the zones of their screen, and what their communication bar is told.
//!
//! What stands in the label bar is not here yet.

mod buttons;
mod code;
mod functions;
mod number;
mod page;
mod pages;
mod panes;
mod places;
mod time;

use core::fmt;

use avionics_base::readings::{Kilohertz, Radio, Reading, Transponder};

use crate::map::Orientation;
use crate::messages::Messages;
use crate::minimums::Minimums;
use crate::panes::Layout;
use crate::screens::Display;
use crate::speed_bugs::SpeedBugs;
use crate::timer::TimerFace;

pub use buttons::Button;
pub use code::{CodeEntry, DIGITS};
pub use functions::{Calculation, Function};
pub use number::NumberEntry;
pub use page::{Before, Page, Screen};
pub use pages::{ROWS, Works, name};
pub use places::{Knob, Places};
pub use time::{TIME_DIGITS, TimeEntry};

/// Units of a controller's screen from left to right. The original does not say how many pixels it has.
/// This is the size of 02537-03a#fig-4-20, and the screen in 02537-03a#fig-1-7 has the same shape.
pub const WIDTH: u32 = 480;
/// Units of a controller's screen from top to bottom, as [`WIDTH`].
pub const HEIGHT: u32 = 640;

/// A zone of a controller's screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    /// The radios, on every screen.
    Communication,
    /// The name of the present screen.
    Title,
    /// What the present screen is for.
    Contents,
    /// The buttons that fit the present screen.
    Buttons,
    /// What the knobs do now.
    Labels,
}

impl Zone {
    /// Every zone, from the upper edge to the knobs.
    pub const ALL: [Self; 5] = [
        Self::Communication,
        Self::Title,
        Self::Contents,
        Self::Buttons,
        Self::Labels,
    ];
}

/// What stands at the right end of the communication bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarEnd {
    /// The transponder, with its mode and its code.
    Transponder,
    /// The button of the traffic map.
    TrafficMap,
}

/// The title of the first screen of a controller that works on `display`.
#[must_use]
pub const fn home(display: Display) -> &'static str {
    match display {
        Display::LeftFlight | Display::RightFlight => "PFD Home",
        Display::MultiFunction => "Home",
    }
}

/// The right end of the communication bar of a controller that works on `display`.
#[must_use]
pub const fn bar_end(display: Display) -> BarEnd {
    match display {
        Display::LeftFlight | Display::RightFlight => BarEnd::TrafficMap,
        Display::MultiFunction => BarEnd::Transponder,
    }
}

/// One of the two radios for talking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Com {
    /// The first.
    One,
    /// The second.
    Two,
}

impl Com {
    /// Both, from left to right.
    pub const ALL: [Self; 2] = [Self::One, Self::Two];
}

/// How far apart the channels are that the crew can choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spacing {
    /// 25 kHz.
    Wide,
    /// 8.33 kHz.
    Narrow,
}

/// What the communication bar is told. Every value comes from a unit of the aircraft or from the crew.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Communication {
    /// The two radios for talking, the first one first.
    pub radios: [Radio; 2],
    /// How far apart their channels are.
    pub spacing: Spacing,
    /// The radio on which the crew talks, if it is known.
    pub microphone: Option<Com>,
    /// Which radios the crew hears, the first one first, if it is known.
    pub heard: Option<[bool; 2]>,
    /// The radio whose standby frequency the knobs change, if there is one.
    pub tuned: Option<Com>,
    /// The number of the transponder that is in use.
    pub transponder_number: u8,
    /// That transponder.
    pub transponder: Transponder,
}

impl Communication {
    /// Nothing is known yet.
    pub const UNKNOWN: Self = Self {
        radios: [Radio {
            active: Reading::no_data(),
            standby: Reading::no_data(),
            selected_to_transmit: Reading::no_data(),
            transmitting: Reading::no_data(),
            receiving: Reading::no_data(),
            squelch_off: Reading::no_data(),
            ident_audio: Reading::no_data(),
            volume: Reading::no_data(),
        }; 2],
        spacing: Spacing::Wide,
        microphone: None,
        heard: None,
        tuned: None,
        transponder_number: 1,
        transponder: Transponder {
            code: Reading::no_data(),
            mode: Reading::no_data(),
            working: Reading::no_data(),
            replying: Reading::no_data(),
            identifying: Reading::no_data(),
            is_on: Reading::no_data(),
            testing: Reading::no_data(),
        },
    };
}

/// What a controller is told.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Controller {
    /// The display that it works on.
    pub works_on: Display,
    /// What its communication bar shows.
    pub communication: Communication,
    /// The screen that it shows.
    pub page: Page,
    /// The system messages, which both controllers have.
    pub messages: Messages,
    /// Whether the button of the messages is lit now, while one of them is new: [`Messages::sign`].
    pub message_sign: bool,
    /// The timer that it works.
    pub timer: TimerFace,
    /// The minimum altitude, which both controllers work.
    pub minimums: Minimums,
    /// The speed bugs, which both controllers work.
    pub speed_bugs: SpeedBugs,
    /// Whether the aircraft stands on its wheels, if that is told.
    pub on_ground: Option<bool>,
    /// What the crew wants at the top of the map. None while this controller has no map to work on.
    pub map: Option<Orientation>,
    /// How the panes of the multi-function display stand for it. None while that has no power.
    pub layout: Option<Layout>,
}

impl Controller {
    /// A controller that works on `display`, shows its first screen, and has been told nothing.
    #[must_use]
    pub fn new(display: Display) -> Self {
        Self {
            works_on: display,
            communication: Communication::UNKNOWN,
            page: Page::default(),
            messages: Messages::default(),
            message_sign: false,
            timer: TimerFace::default(),
            minimums: Minimums::default(),
            speed_bugs: SpeedBugs::default(),
            on_ground: None,
            map: None,
            layout: None,
        }
    }

    /// Whether `button` is seen now. That of the messages comes and goes while one of them is new, as the sign
    /// on the flight displays does. Basis of that: assumed.
    #[must_use]
    pub fn shows(&self, button: Button) -> bool {
        let has_new = self.messages.list().any(|told| told.is_new);
        let is_dark = button == Button::Message && has_new && !self.message_sign;
        !is_dark && self.is_there(button)
    }
}

/// The channel of a radio for talking, which prints as the bar shows it: with two decimals where channels
/// are 25 kHz apart, and with all three where they are closer or where two would name another channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Channel {
    khz: u32,
    spacing: Spacing,
}

impl Channel {
    /// The channel that a radio says it is tuned to. None when it says nothing that can be trusted, or a
    /// frequency on which nobody talks.
    #[must_use]
    pub fn new(tuned: Reading<Kilohertz>, spacing: Spacing) -> Option<Self> {
        let Kilohertz(khz) = tuned.valid()?;
        let is_channel = (118_000.0..=136_992.0).contains(&khz);
        // The nearest whole number, which fits.
        is_channel.then_some(Self {
            khz: (khz + 0.5) as u32,
            spacing,
        })
    }

    /// Whether it prints with two decimals.
    #[must_use]
    pub const fn is_short(self) -> bool {
        matches!(self.spacing, Spacing::Wide) && self.khz.is_multiple_of(25)
    }
}

impl fmt::Display for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (mhz, khz) = (self.khz / 1_000, self.khz % 1_000);
        if self.is_short() {
            write!(f, "{mhz}.{:02}", khz / 10)
        } else {
            write!(f, "{mhz}.{khz:03}")
        }
    }
}

#[cfg(test)]
mod tests;
