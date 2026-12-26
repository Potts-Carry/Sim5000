// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of a touchscreen controller, the buttons in its button bar, and where each of them leads.
//!
//! There are two screens so far, the first one and the one with the messages.

use crate::messages::Messages;
use crate::screens::Display;

/// So many messages have room on the screen: 02537-03a#fig-a-3.
pub const ROWS: usize = 4;

/// The screen that a controller shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    /// The first screen. Its contents are not here yet.
    #[default]
    Home,
    /// The screen 'Notifications' with the system messages.
    Messages {
        /// So many of the newest messages are above what is seen.
        above: usize,
    },
}

/// A button in the button bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// To the screen that was shown before.
    Back,
    /// To the system messages.
    Message,
    /// A page towards the newest message.
    Up,
    /// A page towards the oldest one.
    Down,
}

impl Button {
    /// Every button, from left to right.
    pub const ALL: [Self; 4] = [Self::Back, Self::Message, Self::Up, Self::Down];

    /// Its label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Back => "Back",
            Self::Message => "MSG",
            Self::Up => "Up",
            Self::Down => "Down",
        }
    }
}

impl Page {
    /// Its title on a controller that works on `display`.
    #[must_use]
    pub const fn title(self, display: Display) -> &'static str {
        match self {
            Self::Home => super::home(display),
            Self::Messages { .. } => "Notifications",
        }
    }

    /// Whether `button` is in the button bar while there are these `messages`.
    #[must_use]
    pub fn has(self, button: Button, messages: &Messages) -> bool {
        let is_list = matches!(self, Self::Messages { .. });
        match button {
            Button::Back => is_list,
            Button::Message => messages.list().next().is_some(),
            Button::Up | Button::Down => is_list && messages.list().count() > ROWS,
        }
    }

    /// The screen after a touch of `button`. One that is not there changes nothing.
    ///
    /// Only the first screen leads to the messages, so 'Back' leads to it. That the last page is as full as
    /// the others is assumed.
    #[must_use]
    pub fn after(self, button: Button, messages: &Messages) -> Self {
        if !self.has(button, messages) {
            return self;
        }
        let above = match self {
            Self::Home => 0,
            Self::Messages { above } => above,
        };
        let last = messages.list().count().saturating_sub(ROWS);
        match button {
            Button::Back => Self::Home,
            Button::Message => Self::Messages { above: 0 },
            Button::Up => Self::Messages {
                above: above.saturating_sub(ROWS),
            },
            Button::Down => Self::Messages {
                above: above.saturating_add(ROWS).min(last),
            },
        }
    }
}

#[cfg(test)]
mod tests;
