// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The buttons on the glass of a touchscreen controller.

use avionics_base::transponder::Mode;

use super::Function;
use crate::map::Orientation;
use crate::minimums::Source;
use crate::speed_bugs::{Phase, Speed};
use crate::timer::Counts;

/// A button on the glass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// In the button bar: to the screen that was shown before.
    Back,
    /// In the button bar: to the first screen.
    Home,
    /// In the button bar: to the system messages.
    Message,
    /// In the button bar: a page towards the newest message.
    Up,
    /// In the button bar: a page towards the oldest one.
    Down,
    /// In the button bar: has the pane of this controller take the whole room.
    Full,
    /// In the button bar: gives each controller its pane again.
    Half,
    /// Leads further.
    Function(Function),
    /// On 'Timer': its time, which leads to the keypad.
    Time,
    /// On 'Timer': has it count this way.
    Count(Counts),
    /// On 'Timer': puts it back.
    Reset,
    /// On 'Timer': starts it, or stops it.
    Run,
    /// In the communication bar: the mode of the transponder, which leads to 'Transponder'.
    Transponder,
    /// In the communication bar: the code of the transponder, which leads to the keypad.
    Code,
    /// On 'Transponder': has it work in this mode.
    Choose(Mode),
    /// On the keypad.
    Digit(u8),
    /// On the keypad: takes the last digit back.
    Backspace,
    /// On the keypad: the code for flight under visual rules.
    Visual,
    /// On the keypad: has the transponder identify.
    Identify,
    /// In the button bar: takes the entry.
    Enter,
    /// On 'Minimums': the source, which leads to the window with all of them.
    Source,
    /// In that window: takes the height from here.
    From(Source),
    /// On 'Map Settings': what is up, which leads to the window with all of them.
    Orientation,
    /// In that window: has this up.
    Align(Orientation),
    /// On 'Speed Bugs': shows the speeds of this phase.
    Tab(Phase),
    /// On 'Speed Bugs': puts the bug of this speed on or off.
    Switch(Speed),
    /// On 'Speed Bugs': the value of this speed, which leads to the keypad.
    Speed(Speed),
    /// On 'Speed Bugs': puts every bug of the open tab on, or off.
    All(bool),
    /// On 'Speed Bugs': forgets every value and puts every bug off.
    Restore,
}

impl Button {
    /// Every button on 'Timer'.
    pub const TIMER: [Self; 5] = [
        Self::Time,
        Self::Count(Counts::Up),
        Self::Count(Counts::Down),
        Self::Reset,
        Self::Run,
    ];

    /// Every button on 'Transponder' that does something, from above. 'Auto' and 'TA Only' differ from the
    /// first only in what a traffic system does, and this deck has none.
    pub const MODES: [Self; 3] = [
        Self::Choose(Mode::Altitude),
        Self::Choose(Mode::On),
        Self::Choose(Mode::Standby),
    ];

    /// The greatest digit of a code.
    pub const LAST_DIGIT: u8 = 7;

    /// Every button in the window 'Minimums Source' that does something. There is no altitude that is corrected
    /// for the temperature, and no radio altimeter.
    pub const SOURCES: [Self; 2] = [Self::From(Source::Off), Self::From(Source::Baro)];
}
