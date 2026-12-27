// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a touchscreen controller can show, and what leads back to where.

use avionics_base::time::Time;

use super::{Button, CodeEntry, NumberEntry, TimeEntry};
use crate::speed_bugs::{Phase, Speed};

/// A screen that is reached from the first one, or the first one itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    /// The first screen.
    #[default]
    Home,
    /// 'Utilities'.
    Utilities,
    /// 'Timer'.
    Timer,
    /// 'Minimums', which is a keypad. While something is entered it is [`Page::Minimums`].
    Minimums,
    /// 'PERF'.
    Performance,
    /// 'Speed Bugs' with the tab for this phase open.
    SpeedBugs(Phase),
    /// 'Map Settings'.
    MapSettings,
}

impl Screen {
    /// The only screen that leads to it. The first one has none.
    const fn before(self) -> Self {
        match self {
            Self::Home | Self::Utilities | Self::Performance | Self::MapSettings => Self::Home,
            Self::Timer | Self::Minimums => Self::Utilities,
            Self::SpeedBugs(_) => Self::Performance,
        }
    }
}

/// What was there before a screen that can be opened from everywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Before {
    /// One of the screens.
    Screen(Screen),
    /// 'Transponder', which itself was opened from this screen.
    Transponder(Screen),
}

impl Before {
    const fn page(self) -> Page {
        match self {
            Self::Screen(screen) => Page::Of(screen),
            Self::Transponder(over) => Page::Transponder { over },
        }
    }

    pub(super) const fn screen(self) -> Screen {
        match self {
            Self::Screen(screen) | Self::Transponder(screen) => screen,
        }
    }
}

/// What a controller shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// One of the screens.
    Of(Screen),
    /// The screen 'Notifications' with the system messages.
    Messages {
        /// So many of the newest messages are above what is seen.
        above: usize,
        /// Where it was opened.
        over: Before,
    },
    /// 'Transponder', with its modes.
    Transponder {
        /// The screen from which it was opened.
        over: Screen,
    },
    /// The keypad for the code of the transponder.
    Code {
        /// What has been entered. It is forgotten with the page.
        entry: CodeEntry,
        /// Where it was opened.
        over: Before,
    },
    /// The keypad for the time of the timer, which only 'Timer' opens.
    Time {
        /// What has been entered. It is forgotten with the page.
        entry: TimeEntry,
    },
    /// 'Minimums' after a touch of its keypad.
    Minimums {
        /// What has been entered. It is forgotten with the page.
        entry: NumberEntry,
    },
    /// The window 'Minimums Source' over 'Minimums'.
    Source {
        /// What has been entered below it, which stays.
        entry: NumberEntry,
    },
    /// The window 'Map Orientation' over 'Map Settings'.
    Orientation,
    /// The keypad for one of the speeds, which only 'Speed Bugs' opens.
    Speed {
        /// The speed that it is for.
        speed: Speed,
        /// What has been entered. It is forgotten with the page.
        entry: NumberEntry,
    },
}

impl Default for Page {
    fn default() -> Self {
        Self::HOME
    }
}

impl Page {
    /// The first screen.
    pub const HOME: Self = Self::Of(Screen::Home);

    /// The digits that an altitude has room for.
    pub(super) const FEET: u32 = 5;
    /// And a speed.
    pub(super) const KNOTS: u32 = 3;

    /// 'Minimums' with this `entry`.
    pub(super) fn minimums(entry: NumberEntry) -> Self {
        match entry {
            NumberEntry::Present => Self::Of(Screen::Minimums),
            NumberEntry::Typed(_) | NumberEntry::Turned(_) => Self::Minimums { entry },
        }
    }

    /// What has been entered on 'Minimums', if this is that screen.
    #[must_use]
    pub const fn minimums_entry(self) -> Option<NumberEntry> {
        match self {
            Self::Of(Screen::Minimums) => Some(NumberEntry::Present),
            Self::Minimums { entry } => Some(entry),
            _ => None,
        }
    }

    /// What stays when another screen is opened over this one. The list of the messages and the keypad do not:
    /// 'Back' leads to where they were opened.
    pub(super) const fn stays(self) -> Before {
        match self {
            Self::Of(screen) => Before::Screen(screen),
            Self::Transponder { over } => Before::Transponder(over),
            Self::Messages { over, .. } | Self::Code { over, .. } => over,
            Self::Time { .. } => Before::Screen(Screen::Timer),
            Self::Minimums { .. } | Self::Source { .. } => Before::Screen(Screen::Minimums),
            Self::Orientation => Before::Screen(Screen::MapSettings),
            Self::Speed { speed, .. } => Before::Screen(Screen::SpeedBugs(speed.phase())),
        }
    }

    /// The page that 'Back' leads to.
    pub(super) fn before(self) -> Self {
        match self {
            Self::Of(screen) => Self::Of(screen.before()),
            Self::Transponder { over } => Self::Of(over),
            Self::Messages { over, .. } | Self::Code { over, .. } => over.page(),
            Self::Time { .. } => Self::Of(Screen::Timer),
            Self::Minimums { .. } => Self::Of(Screen::Minimums.before()),
            Self::Source { entry } => Self::minimums(entry),
            Self::Orientation => Self::Of(Screen::MapSettings),
            Self::Speed { speed, .. } => Self::Of(Screen::SpeedBugs(speed.phase())),
        }
    }

    /// The keypad after a touch of one of its own buttons.
    pub(super) fn entered(self, button: Button, now: Time) -> Self {
        match self {
            Self::Code { entry, over } => Self::Code {
                entry: match button {
                    Button::Digit(digit) => entry.with(digit, now),
                    Button::Visual => CodeEntry::Visual,
                    _ => entry.without_last(),
                },
                over,
            },
            Self::Time { entry } => Self::Time {
                entry: match button {
                    Button::Digit(digit) => entry.with(digit),
                    _ => entry.without_last(),
                },
            },
            Self::Speed { speed, entry } => Self::Speed {
                speed,
                entry: match button {
                    Button::Digit(digit) => entry.with(digit, Self::KNOTS),
                    _ => entry.without_last(),
                },
            },
            _ => self.minimums_entry().map_or(self, |entry| {
                Self::minimums(match button {
                    Button::Digit(digit) => entry.with(digit, Self::FEET),
                    _ => entry.without_last(),
                })
            }),
        }
    }

    /// Whether something has been entered that 'Cancel' gives up.
    #[must_use]
    pub fn has_entry(self) -> bool {
        match self {
            Self::Code { entry, .. } => entry != CodeEntry::Present,
            Self::Time { entry } => entry != TimeEntry::Present,
            Self::Speed { entry, .. } => entry != NumberEntry::Present,
            Self::Minimums { .. } => true,
            _ => false,
        }
    }
}
