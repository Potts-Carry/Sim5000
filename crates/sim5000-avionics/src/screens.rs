// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The three display units, and what each shows in each of its modes.
//!
//! It says what may stand on a screen, not who chooses it: which controller has a pane and what is
//! in it comes from the shared core. The touchscreen controllers are not here, since the original
//! does not say how many pixels they have.

/// Pixels of a display unit from left to right.
pub const WIDTH: u32 = 1920;
/// Pixels of a display unit from top to bottom.
pub const HEIGHT: u32 = 1200;
/// Keys below the screen of a display unit.
pub const KEYS: u32 = 12;

/// Split Mode: the part of [`WIDTH`] that the pane has, in per cent.
pub const SPLIT_PANE: u32 = 39;
/// Split Mode: the middle of attitude and compass, in per cent of the width that the pane leaves, from
/// the left edge of that part on both flight displays.
pub const SPLIT_MIDDLE: u32 = 46;
/// The part of [`WIDTH`] from the airspeed to the vertical speed, in per cent, in Full and in Split Mode.
pub const INSTRUMENTS: u32 = 57;
/// The part of [`WIDTH`] that the compass has, in per cent, in Full and in Split Mode.
pub const COMPASS: u32 = 27;

/// A display unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Display {
    /// The flight display of the left pilot.
    LeftFlight,
    /// The multi-function display.
    MultiFunction,
    /// The flight display of the right pilot.
    RightFlight,
}

impl Display {
    /// Every display unit, from left to right.
    pub const ALL: [Self; 3] = [Self::LeftFlight, Self::MultiFunction, Self::RightFlight];
}

/// How the screen of a display unit is divided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode {
    /// A flight display has its instruments alone, the multi-function display one large pane.
    Full,
    /// A flight display has a pane beside its instruments.
    Split,
    /// The multi-function display has two panes.
    Half,
    /// One display has what otherwise two have, because another failed or the crew chose it.
    Reversion,
}

/// The flight instruments on a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruments {
    /// They have the whole screen.
    Whole,
    /// Their part of the screen is narrower and leaves room for something else.
    Narrow,
}

/// The engine indications with the crew alerts on a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engines {
    /// As in normal operation.
    Normal,
    /// In less room, beside the flight instruments.
    Condensed,
}

/// Where a pane stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// At the left of the flight instruments.
    LeftOfInstruments,
    /// At the right of the flight instruments.
    RightOfInstruments,
    /// All that the engine indications leave of the multi-function display.
    Large,
    /// The left half of that.
    LeftHalf,
    /// The right half of that.
    RightHalf,
    /// Below the condensed engine indications.
    BelowEngines,
}

/// What a display unit shows in one of its modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// The requirements that ask for it.
    pub rows: &'static [&'static str],
    /// The display unit.
    pub display: Display,
    /// Its mode.
    pub mode: Mode,
    /// The flight instruments, if they are there.
    pub instruments: Option<Instruments>,
    /// The engine indications, if they are there.
    pub engines: Option<Engines>,
    /// The places for panes, from left to right.
    pub panes: &'static [Place],
}

/// A flight display in normal operation.
const fn flight(
    rows: &'static [&'static str],
    display: Display,
    mode: Mode,
    instruments: Instruments,
    panes: &'static [Place],
) -> Screen {
    Screen {
        rows,
        display,
        mode,
        instruments: Some(instruments),
        engines: None,
        panes,
    }
}

/// The multi-function display in normal operation.
const fn multi_function(mode: Mode, panes: &'static [Place]) -> Screen {
    Screen {
        rows: &["SYS-004", "SYS-152"],
        display: Display::MultiFunction,
        mode,
        instruments: None,
        engines: Some(Engines::Normal),
        panes,
    }
}

/// Any display in reversion.
///
/// The original shows it for the multi-function display and for one flight display, without saying
/// which. That the other flight display has the same places is derived.
const fn reversion(display: Display) -> Screen {
    Screen {
        rows: &["SYS-186", "SYS-187"],
        display,
        mode: Mode::Reversion,
        instruments: Some(Instruments::Narrow),
        engines: Some(Engines::Condensed),
        panes: &[Place::BelowEngines],
    }
}

/// Every mode of every display unit. A mode that is not here for a display does not exist there.
pub const SCREENS: [Screen; 9] = [
    flight(
        &["SYS-003", "SYS-180"],
        Display::LeftFlight,
        Mode::Full,
        Instruments::Whole,
        &[],
    ),
    flight(
        &["SYS-003", "SYS-181"],
        Display::LeftFlight,
        Mode::Split,
        Instruments::Narrow,
        &[Place::LeftOfInstruments],
    ),
    reversion(Display::LeftFlight),
    multi_function(Mode::Full, &[Place::Large]),
    multi_function(Mode::Half, &[Place::LeftHalf, Place::RightHalf]),
    reversion(Display::MultiFunction),
    flight(
        &["SYS-005", "SYS-180"],
        Display::RightFlight,
        Mode::Full,
        Instruments::Whole,
        &[],
    ),
    flight(
        &["SYS-005", "SYS-181"],
        Display::RightFlight,
        Mode::Split,
        Instruments::Narrow,
        &[Place::RightOfInstruments],
    ),
    reversion(Display::RightFlight),
];

/// What `display` shows in `mode`, or `None` if it has no such mode.
pub fn screen(display: Display, mode: Mode) -> Option<&'static Screen> {
    SCREENS
        .iter()
        .find(|screen| screen.display == display && screen.mode == mode)
}
