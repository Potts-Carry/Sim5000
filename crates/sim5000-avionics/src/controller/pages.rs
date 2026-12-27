// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of a touchscreen controller, and what a touch of each button does.

use avionics_base::readings::{Unit, UnitKind};
use avionics_base::time::Time;
use avionics_base::transponder::{Mode, Squawk, Working};

use super::{
    BarEnd, Button, Calculation, CodeEntry, Controller, Function, Knob, NumberEntry, Page, Screen,
    TimeEntry,
};
use crate::crew::Side;
use crate::messages::Messages;
use crate::minimums::Minimums;
use crate::panes::{Layout, Panes};
use crate::speed_bugs::{Phase, Speed, SpeedBugs};
use crate::timer::Timer;

/// So many messages have room on the screen: 02537-03a#fig-a-3.
pub const ROWS: usize = 4;

/// What the buttons of a controller work beside its own page.
#[derive(Debug)]
pub struct Works<'a> {
    /// The system messages.
    pub messages: &'a mut Messages,
    /// The timer of the flight display on the side of the controller.
    pub timer: &'a mut Timer,
    /// The minimum altitude.
    pub minimums: &'a mut Minimums,
    /// The speed bugs.
    pub speed_bugs: &'a mut SpeedBugs,
    /// The side of this controller and the panes of the multi-function display, if that has power.
    pub panes: Option<(Side, &'a mut Panes)>,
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
            Page::Of(Screen::Performance) => "PERF",
            Page::Of(Screen::SpeedBugs(_)) => "Speed Bugs",
            Page::Speed { speed, .. } => name(speed),
            Page::Of(Screen::MapSettings) => "Map Settings",
            Page::Orientation => "Map Orientation",
            Page::Messages { .. } => "Notifications",
            Page::Transponder { .. } => "Transponder",
            Page::Code { .. } if self.communication.transponder_number == 2 => "Transponder 2",
            Page::Code { .. } => "Transponder 1",
        }
    }

    /// The screen that `function` opens, if it opens one now. The one of a pane that is shown leads to its
    /// settings.
    #[must_use]
    pub const fn opens(&self, function: Function) -> Option<Screen> {
        match (function, self.map) {
            // Between the two lies a choice of charts where there are any, and here are none.
            (Function::Map, Some(_)) => Some(Screen::MapSettings),
            _ => function.opens(),
        }
    }

    /// The lines of the label of `function`.
    #[must_use]
    pub const fn label(&self, function: Function) -> &'static [&'static str] {
        match (function, self.map) {
            (Function::Map, Some(_)) => &["Map", "Settings"],
            _ => function.label(),
        }
    }

    /// Whether `button` is on the glass, though it may be subdued.
    #[must_use]
    pub fn is_there(&self, button: Button) -> bool {
        let is_code = matches!(self.page, Page::Code { .. });
        let is_minimums = self.page.minimums_entry().is_some();
        let is_number = is_minimums || matches!(self.page, Page::Time { .. } | Page::Speed { .. });
        let is_speeds = matches!(self.page, Page::Of(Screen::SpeedBugs(_)));
        match button {
            Button::Back | Button::Home => self.page != Page::HOME,
            Button::Message => self.messages.list().next().is_some(),
            // The map, the only pane yet, can have the whole room.
            Button::Full => self.layout == Some(Layout::Half),
            Button::Half => matches!(self.layout, Some(Layout::Full | Layout::Other)),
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
            Button::Orientation => self.page == Page::Of(Screen::MapSettings),
            Button::Align(_) => self.page == Page::Orientation,
            Button::Tab(_) | Button::All(_) | Button::Restore => is_speeds,
            Button::Switch(speed) | Button::Speed(speed) => {
                self.page == Page::Of(Screen::SpeedBugs(speed.phase()))
            }
        }
    }

    /// Whether `button` is there and does something. One that does not is subdued: SYS-085.
    #[must_use]
    pub fn has(&self, button: Button) -> bool {
        let transponder = &self.communication.transponder;
        let does = match button {
            Button::Function(function) => {
                self.opens(function).is_some() || self.brings_pane(function)
            }
            Button::Orientation | Button::Align(_) => self.map.is_some(),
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
                Page::Speed { entry, .. } => {
                    entry == NumberEntry::Present || knots(entry.number()).is_some()
                }
                page => match page.minimums_entry() {
                    Some(NumberEntry::Present) => true,
                    Some(entry) => altitude(entry.number()).is_some(),
                    None => false,
                },
            },
            Button::Identify => {
                let works = transponder.working.known() != Some(Working::Standby);
                works && matches!(transponder.mode.known(), Some(Mode::On | Mode::Altitude))
            }
            Button::Switch(speed) => self.speed_bugs.value(speed).is_some(),
            // The figures of the original have no frame round this value.
            Button::Speed(speed) => speed != Speed::EnRoute,
            Button::All(on) => self.can_switch_all(on),
            _ => true,
        };
        does && self.is_there(button)
    }

    /// Whether 'All On' or 'All Off' would change a bug of the open tab.
    fn can_switch_all(&self, on: bool) -> bool {
        let Page::Of(Screen::SpeedBugs(phase)) = self.page else {
            return false;
        };
        let bugs = &self.speed_bugs;
        let changes = |speed: &Speed| bugs.value(*speed).is_some() && bugs.is_on(*speed) != on;
        phase.speeds().iter().any(changes)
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
            Button::Back | Button::Enter | Button::From(_) | Button::Align(_) => page.before(),
            Button::Orientation => Page::Orientation,
            Button::Message => Page::Messages {
                above: 0,
                over: page.stays(),
            },
            Button::Up | Button::Down => self.scrolled(button),
            Button::Function(Function::Of(Calculation::SpeedBugs)) => {
                let phase = if self.on_ground == Some(false) {
                    Phase::Landing
                } else {
                    Phase::Takeoff
                };
                Page::Of(Screen::SpeedBugs(phase))
            }
            Button::Function(function) => self.opens(function).map_or(page, Page::Of),
            Button::Tab(phase) => Page::Of(Screen::SpeedBugs(phase)),
            Button::Speed(speed) => Page::Speed {
                speed,
                entry: NumberEntry::Present,
            },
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
            | Button::Full
            | Button::Half
            | Button::Reset
            | Button::Run
            | Button::Choose(_)
            | Button::Switch(_)
            | Button::All(_)
            | Button::Restore
            | Button::Identify => page,
        }
    }

    /// Does what a touch of `button` at `now` does, to its page and to what it `works`. Gives what the
    /// transponder is asked, if it is asked something. The host hands that to the transponder of the deck, and
    /// the bar shows it when that one says so.
    #[must_use = "the transponder has to be asked"]
    pub fn touch(&mut self, button: Button, now: Time, works: Works<'_>) -> Option<Squawk> {
        let Works {
            messages,
            timer,
            minimums,
            speed_bugs,
            panes,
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
            self.enter(timer, minimums, speed_bugs);
        }
        self.work_speeds(button, speed_bugs);
        self.page = self.after(button, now);
        match button {
            Button::Message => messages.look(),
            Button::Count(counts) => timer.count(counts),
            Button::Reset => timer.reset(),
            Button::Run => timer.start_or_stop(),
            Button::From(source) => minimums.choose(source),
            _ => {}
        }
        if let Some((side, panes)) = panes {
            self.arrange(button, side, panes);
        }
        asks
    }

    /// Does what so many `clicks` of `knob` do, to the right above zero. They enter what the keypad enters, so
    /// they do nothing without one, or while its digits do nothing.
    pub fn turn(&mut self, knob: Knob, clicks: i8) {
        if self.has(Button::Digit(0)) {
            self.page = self.turned(knob, clicks);
        }
    }

    /// The keypad after so many `clicks` of `knob`.
    fn turned(&self, knob: Knob, clicks: i8) -> Page {
        match self.page {
            Page::Code { entry, over } => {
                let present = self.communication.transponder.code.known();
                let entry = entry.turned(knob, clicks, present);
                Page::Code { entry, over }
            }
            Page::Time { entry } => {
                let entry = entry.turned(knob, clicks, self.timer.digits());
                Page::Time { entry }
            }
            Page::Speed { speed, entry } => {
                let present = self.speed_bugs.value(speed);
                let entry = entry.turned(knob, clicks, Page::KNOTS, present);
                Page::Speed { speed, entry }
            }
            page => page.minimums_entry().map_or(page, |entry| {
                let present = Some(self.minimums.feet());
                Page::minimums(entry.turned(knob, clicks, Page::FEET, present))
            }),
        }
    }

    /// Does what `button` does to the `speed_bugs`.
    fn work_speeds(&self, button: Button, speed_bugs: &mut SpeedBugs) {
        match (button, self.page) {
            (Button::Switch(speed), _) => speed_bugs.switch(speed, !speed_bugs.is_on(speed)),
            (Button::All(on), Page::Of(Screen::SpeedBugs(phase))) => {
                speed_bugs.switch_all(phase, on)
            }
            (Button::Restore, _) => speed_bugs.restore(),
            _ => {}
        }
    }

    /// Gives what has been entered to what the page is for.
    fn enter(&self, timer: &mut Timer, minimums: &mut Minimums, speed_bugs: &mut SpeedBugs) {
        if let Page::Speed { speed, entry } = self.page
            && let Some(knots) = knots(entry.number())
        {
            speed_bugs.set(speed, knots);
        }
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

/// What the buttons and the keypad call a speed. Those for landing have no figure: they are named after the
/// others. Basis of that: assumed.
#[must_use]
pub const fn name(speed: Speed) -> &'static str {
    match speed {
        Speed::Decision => "V1",
        Speed::Rotation => "Vr",
        Speed::Safety => "V2",
        Speed::EnRoute => "Venr",
        Speed::Reference => "Vref",
        Speed::Approach => "Vapp",
    }
}

/// The speed that has been entered, if it can be set.
fn knots(entered: Option<u32>) -> Option<u16> {
    let knots = u16::try_from(entered?).ok()?;
    (1..=SpeedBugs::MOST_KT).contains(&knots).then_some(knots)
}

/// The minimum altitude that has been entered, if it can be set.
fn altitude(feet: Option<u32>) -> Option<u16> {
    let feet = u16::try_from(feet?).ok()?;
    (feet <= Minimums::MOST_FT).then_some(feet)
}

#[cfg(test)]
mod tests;
