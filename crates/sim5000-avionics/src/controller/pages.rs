// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of a touchscreen controller, and what a touch of each button does.

use avionics_base::readings::{Unit, UnitKind};
use avionics_base::time::Time;
use avionics_base::transponder::{Mode, Squawk, Working};

use super::{BarEnd, Button, CodeEntry, Controller, Function, NumberEntry, TimeEntry};
use crate::messages::Messages;
use crate::minimums::Minimums;
use crate::timer::Timer;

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
    /// 'Minimums', which is a keypad. While something is entered it is [`Page::Minimums`].
    Minimums,
}

impl Screen {
    /// The only screen that leads to it. The first one has none.
    const fn before(self) -> Self {
        match self {
            Self::Home | Self::Utilities => Self::Home,
            Self::Timer | Self::Minimums => Self::Utilities,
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

    const fn screen(self) -> Screen {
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
}

impl Default for Page {
    fn default() -> Self {
        Self::HOME
    }
}

/// What the buttons of a controller work beside its own page.
#[derive(Debug)]
pub struct Works<'a> {
    /// The system messages.
    pub messages: &'a mut Messages,
    /// The timer of the flight display on the side of the controller.
    pub timer: &'a mut Timer,
    /// The minimum altitude.
    pub minimums: &'a mut Minimums,
}

impl Page {
    /// The first screen.
    pub const HOME: Self = Self::Of(Screen::Home);

    /// The digits that an altitude has room for.
    const FEET: u32 = 5;

    /// 'Minimums' with this `entry`.
    fn minimums(entry: NumberEntry) -> Self {
        match entry {
            NumberEntry::Present => Self::Of(Screen::Minimums),
            NumberEntry::Typed(_) => Self::Minimums { entry },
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
    const fn stays(self) -> Before {
        match self {
            Self::Of(screen) => Before::Screen(screen),
            Self::Transponder { over } => Before::Transponder(over),
            Self::Messages { over, .. } | Self::Code { over, .. } => over,
            Self::Time { .. } => Before::Screen(Screen::Timer),
            Self::Minimums { .. } | Self::Source { .. } => Before::Screen(Screen::Minimums),
        }
    }

    /// The page that 'Back' leads to.
    fn before(self) -> Self {
        match self {
            Self::Of(screen) => Self::Of(screen.before()),
            Self::Transponder { over } => Self::Of(over),
            Self::Messages { over, .. } | Self::Code { over, .. } => over.page(),
            Self::Time { .. } => Self::Of(Screen::Timer),
            Self::Minimums { .. } => Self::Of(Screen::Minimums.before()),
            Self::Source { entry } => Self::minimums(entry),
        }
    }

    /// The keypad after a touch of one of its own buttons.
    fn entered(self, button: Button, now: Time) -> Self {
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
            Self::Minimums { .. } => true,
            _ => false,
        }
    }
}

impl Controller {
    /// The title of its page.
    #[must_use]
    pub const fn title(&self) -> &'static str {
        match self.page {
            Page::Of(Screen::Home) => super::home(self.works_on),
            Page::Of(Screen::Utilities) => "Utilities",
            Page::Of(Screen::Timer) | Page::Time { .. } => "Timer",
            Page::Of(Screen::Minimums) | Page::Minimums { .. } => "Minimums",
            Page::Source { .. } => "Minimums Source",
            Page::Messages { .. } => "Notifications",
            Page::Transponder { .. } => "Transponder",
            Page::Code { .. } if self.communication.transponder_number == 2 => "Transponder 2",
            Page::Code { .. } => "Transponder 1",
        }
    }

    /// Whether `button` is on the glass, though it may be subdued.
    #[must_use]
    pub fn is_there(&self, button: Button) -> bool {
        let is_code = matches!(self.page, Page::Code { .. });
        let is_minimums = self.page.minimums_entry().is_some();
        let is_number = is_minimums || matches!(self.page, Page::Time { .. });
        match button {
            Button::Back | Button::Home => self.page != Page::HOME,
            Button::Message => self.messages.list().next().is_some(),
            Button::Up | Button::Down => {
                let is_list = matches!(self.page, Page::Messages { .. });
                is_list && self.messages.list().count() > ROWS
            }
            Button::Function(function) => match self.page {
                Page::Of(screen) => {
                    let mut rows = Function::rows(screen).iter();
                    rows.any(|row| row.contains(&function))
                }
                _ => false,
            },
            Button::Time | Button::Count(_) | Button::Reset | Button::Run => {
                self.page == Page::Of(Screen::Timer)
            }
            Button::Transponder | Button::Code => {
                super::bar_end(self.works_on) == BarEnd::Transponder
            }
            Button::Choose(_) => matches!(self.page, Page::Transponder { .. }),
            Button::Digit(digit) => {
                is_code && digit <= Button::LAST_DIGIT || is_number && digit <= 9
            }
            Button::Backspace | Button::Enter => is_code || is_number,
            Button::Visual | Button::Identify => is_code,
            Button::Source => is_minimums,
            Button::From(_) => matches!(self.page, Page::Source { .. }),
        }
    }

    /// Whether `button` is there and does something. One that does not is subdued: SYS-085.
    #[must_use]
    pub fn has(&self, button: Button) -> bool {
        let transponder = &self.communication.transponder;
        let does = match button {
            Button::Function(function) => function.opens().is_some(),
            // At the ends of the list there is nowhere to go.
            Button::Up | Button::Down => self.scrolled(button) != self.page,
            // Nobody is asked who does not say what he does.
            Button::Choose(_) => transponder.mode.known().is_some(),
            Button::Digit(_) | Button::Backspace | Button::Visual => {
                !matches!(self.page, Page::Code { .. }) || transponder.code.known().is_some()
            }
            Button::Enter => match self.page {
                Page::Code { entry, .. } => {
                    entry == CodeEntry::Present
                        || (entry.code().is_some() && transponder.code.known().is_some())
                }
                Page::Time { entry } => entry == TimeEntry::Present || entry.seconds().is_some(),
                page => match page.minimums_entry() {
                    Some(NumberEntry::Typed(feet)) => altitude(feet).is_some(),
                    entry => entry.is_some(),
                },
            },
            Button::Identify => {
                let works = transponder.working.known() != Some(Working::Standby);
                works && matches!(transponder.mode.known(), Some(Mode::On | Mode::Altitude))
            }
            _ => true,
        };
        does && self.is_there(button)
    }

    /// The part of the list that 'Up' or 'Down' leads to. That the last page is as full as the others is
    /// assumed.
    fn scrolled(&self, button: Button) -> Page {
        let Page::Messages { above, over } = self.page else {
            return self.page;
        };
        let last = self.messages.list().count().saturating_sub(ROWS);
        let above = match button {
            Button::Up => above.saturating_sub(ROWS),
            Button::Down => above.saturating_add(ROWS).min(last),
            _ => above,
        };
        Page::Messages { above, over }
    }

    /// The page after a touch of `button` at `now`. One that does nothing changes nothing.
    fn after(&self, button: Button, now: Time) -> Page {
        let page = self.page;
        match button {
            Button::Home => Page::HOME,
            Button::Back | Button::Enter | Button::From(_) => page.before(),
            Button::Message => Page::Messages {
                above: 0,
                over: page.stays(),
            },
            Button::Up | Button::Down => self.scrolled(button),
            Button::Function(function) => function.opens().map_or(page, Page::Of),
            Button::Transponder => Page::Transponder {
                over: page.stays().screen(),
            },
            // What has been entered stays when its own button is touched again.
            Button::Code if matches!(page, Page::Code { .. }) => page,
            Button::Code => Page::Code {
                entry: CodeEntry::Present,
                over: page.stays(),
            },
            Button::Time => Page::Time {
                entry: TimeEntry::Present,
            },
            Button::Digit(_) | Button::Backspace | Button::Visual => page.entered(button, now),
            Button::Source => page
                .minimums_entry()
                .map_or(page, |entry| Page::Source { entry }),
            Button::Count(_)
            | Button::Reset
            | Button::Run
            | Button::Choose(_)
            | Button::Identify => page,
        }
    }

    /// Does what a touch of `button` at `now` does, to its page and to what it `works`. Gives what the transponder is asked, if it is asked something. The host hands that
    /// to the transponder of the deck, and the bar shows it when that one says so.
    #[must_use = "the transponder has to be asked"]
    pub fn touch(&mut self, button: Button, now: Time, works: Works<'_>) -> Option<Squawk> {
        let Works {
            messages,
            timer,
            minimums,
        } = works;
        if !self.has(button) {
            return None;
        }
        let nothing = self.nothing_asked();
        let asks = match button {
            Button::Choose(mode) => Some(Squawk {
                mode: Some(mode),
                ..nothing
            }),
            Button::Identify => Some(Squawk {
                ident: true,
                ..nothing
            }),
            Button::Enter => self.new_code(),
            _ => None,
        };
        if button == Button::Enter {
            self.enter(timer, minimums);
        }
        self.page = self.after(button, now);
        match button {
            Button::Message => messages.look(),
            Button::Count(counts) => timer.count(counts),
            Button::Reset => timer.reset(),
            Button::Run => timer.start_or_stop(),
            Button::From(source) => minimums.choose(source),
            _ => {}
        }
        asks
    }

    /// Gives what has been entered to the `timer` or to the `minimums`.
    fn enter(&self, timer: &mut Timer, minimums: &mut Minimums) {
        if let Page::Time { entry } = self.page
            && let Some(seconds) = entry.seconds()
        {
            timer.give(seconds);
        }
        let entry = self.page.minimums_entry();
        if let Some(feet) = entry.and_then(|entry| altitude(entry.number())) {
            minimums.set(feet);
        }
    }

    /// Goes on to `now`: a whole code counts by itself after a while. Gives what the transponder is asked then.
    /// When it cannot be asked at that moment, the code waits for 'Enter', so that it never changes by itself
    /// at some later time: SYS-335.
    #[must_use = "the transponder has to be asked"]
    pub fn step(&mut self, now: Time) -> Option<Squawk> {
        let Page::Code { entry, over } = self.page else {
            return None;
        };
        if !entry.counts_at(now) {
            return None;
        }
        if !self.has(Button::Enter) {
            let entry = entry.waiting();
            self.page = Page::Code { entry, over };
            return None;
        }
        let asks = self.new_code();
        self.page = self.page.before();
        asks
    }

    const fn nothing_asked(&self) -> Squawk {
        Squawk::nothing(Unit {
            kind: UnitKind::Transponder,
            number: self.communication.transponder_number,
        })
    }

    fn new_code(&self) -> Option<Squawk> {
        let Page::Code { entry, .. } = self.page else {
            return None;
        };
        entry.code().map(|code| Squawk {
            code: Some(code),
            ..self.nothing_asked()
        })
    }
}

/// The minimum altitude that has been entered, if it can be set.
fn altitude(feet: Option<u32>) -> Option<u16> {
    let feet = u16::try_from(feet?).ok()?;
    (feet <= Minimums::MOST_FT).then_some(feet)
}

#[cfg(test)]
mod tests;
