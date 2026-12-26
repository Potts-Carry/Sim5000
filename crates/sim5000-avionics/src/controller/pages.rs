// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of a touchscreen controller, the buttons on them, and what a touch of each does.

use super::Function;
use crate::messages::Messages;
use crate::screens::Display;
use crate::timer::{Counts, Timer};

/// So many messages have room on the screen: 02537-03a#fig-a-3.
pub const ROWS: usize = 4;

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
}

impl Screen {
    /// The only screen that leads to it. The first one has none.
    const fn before(self) -> Self {
        match self {
            Self::Home | Self::Utilities => Self::Home,
            Self::Timer => Self::Utilities,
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
        /// The screen from which it was opened.
        over: Screen,
    },
}

impl Default for Page {
    fn default() -> Self {
        Self::HOME
    }
}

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
    /// Leads further.
    Function(Function),
    /// On 'Timer': has it count this way.
    Count(Counts),
    /// On 'Timer': puts it back.
    Reset,
    /// On 'Timer': starts it, or stops it.
    Run,
}

impl Button {
    /// Every button on 'Timer' that does something. The time cannot be given yet: this deck has no keypad.
    pub const TIMER: [Self; 4] = [
        Self::Count(Counts::Up),
        Self::Count(Counts::Down),
        Self::Reset,
        Self::Run,
    ];
}

impl Page {
    /// The first screen.
    pub const HOME: Self = Self::Of(Screen::Home);

    /// Its title on a controller that works on `display`.
    #[must_use]
    pub const fn title(self, display: Display) -> &'static str {
        match self {
            Self::Of(Screen::Home) => super::home(display),
            Self::Of(Screen::Utilities) => "Utilities",
            Self::Of(Screen::Timer) => "Timer",
            Self::Messages { .. } => "Notifications",
        }
    }

    /// Whether `button` is on the glass while there are these `messages`, though it may be subdued.
    #[must_use]
    pub fn shows(self, button: Button, messages: &Messages) -> bool {
        let is_list = matches!(self, Self::Messages { .. });
        match button {
            Button::Back | Button::Home => self != Self::HOME,
            Button::Message => messages.list().next().is_some(),
            Button::Up | Button::Down => is_list && messages.list().count() > ROWS,
            Button::Function(function) => match self {
                Self::Of(screen) => {
                    let mut rows = Function::rows(screen).iter();
                    rows.any(|row| row.contains(&function))
                }
                Self::Messages { .. } => false,
            },
            Button::Count(_) | Button::Reset | Button::Run => self == Self::Of(Screen::Timer),
        }
    }

    /// Whether `button` is there and does something. One that does not is subdued: SYS-085.
    #[must_use]
    pub fn has(self, button: Button, messages: &Messages) -> bool {
        let does = match button {
            Button::Function(function) => function.opens().is_some(),
            // At the ends of the list there is nowhere to go.
            Button::Up | Button::Down => self.scrolled(button, messages) != self,
            _ => true,
        };
        does && self.shows(button, messages)
    }

    /// The part of the list that 'Up' or 'Down' leads to. That the last page is as full as the others is
    /// assumed.
    fn scrolled(self, button: Button, messages: &Messages) -> Self {
        let Self::Messages { above, over } = self else {
            return self;
        };
        let last = messages.list().count().saturating_sub(ROWS);
        let above = match button {
            Button::Up => above.saturating_sub(ROWS),
            Button::Down => above.saturating_add(ROWS).min(last),
            _ => above,
        };
        Self::Messages { above, over }
    }

    /// The screen after a touch of `button`. One that does nothing changes nothing.
    #[must_use]
    pub fn after(self, button: Button, messages: &Messages) -> Self {
        if !self.has(button, messages) {
            return self;
        }
        match button {
            Button::Home => Self::HOME,
            Button::Back => Self::Of(match self {
                Self::Of(screen) => screen.before(),
                Self::Messages { over, .. } => over,
            }),
            Button::Message => Self::Messages {
                above: 0,
                over: match self {
                    Self::Of(screen) => screen,
                    Self::Messages { over, .. } => over,
                },
            },
            Button::Up | Button::Down => self.scrolled(button, messages),
            Button::Function(function) => function.opens().map_or(self, Self::Of),
            Button::Count(_) | Button::Reset | Button::Run => self,
        }
    }

    /// Does what a touch of `button` does: to this page, to the `messages` when their list is opened, and to
    /// the `timer`.
    pub fn touch(&mut self, button: Button, messages: &mut Messages, timer: &mut Timer) {
        if !self.has(button, messages) {
            return;
        }
        *self = self.after(button, messages);
        match button {
            Button::Message => messages.look(),
            Button::Count(counts) => timer.count(counts),
            Button::Reset => timer.reset(),
            Button::Run => timer.start_or_stop(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
