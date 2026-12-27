// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The knobs in the cockpit that this deck feels, and what the crew does with each.

use sim_avionics_bay::{PanelControl, PanelUse, StepsTurned};
use sim5000_avionics::controller::{Button, Knob};
use sim5000_avionics::crew::{Act, Side};

/// The controller of the autopilot, as the model of the cockpit calls it.
const GUIDANCE: &str = "guidance_panel";

/// A knob, or its push.
#[derive(Debug, Clone, Copy)]
enum Hand {
    Heading,
    HeadingPush,
    /// It does nothing alone: see [`Act::TurnAltitude`].
    AltitudePush,
    Altitude,
    Setting(Side),
    SettingPush(Side),
    /// A right knob below the controller of a side.
    Entry(Side, Knob),
    EntryPush(Side),
    /// The joystick below the controller of a side, when it is turned.
    Joystick(Side),
}

/// Every one that does something. One for a function that the deck does not have is left out, so nobody turns
/// a knob in vain: there are no courses and no autopilot yet.
///
/// Of a knob and its push that come in one step, that of the altitude is pushed first and any other is turned
/// first. Basis of that: assumed.
const HANDS: [Hand; 16] = [
    Hand::Heading,
    Hand::HeadingPush,
    Hand::AltitudePush,
    Hand::Altitude,
    Hand::Setting(Side::Left),
    Hand::SettingPush(Side::Left),
    Hand::Setting(Side::Right),
    Hand::SettingPush(Side::Right),
    Hand::Entry(Side::Left, Knob::Large),
    Hand::Entry(Side::Left, Knob::Small),
    Hand::EntryPush(Side::Left),
    Hand::Entry(Side::Right, Knob::Large),
    Hand::Entry(Side::Right, Knob::Small),
    Hand::EntryPush(Side::Right),
    Hand::Joystick(Side::Left),
    Hand::Joystick(Side::Right),
];

/// The display controller of a side, as the model of the cockpit calls it.
const fn display_controller(side: Side) -> &'static str {
    match side {
        Side::Left => "pfd_controller_left",
        Side::Right => "pfd_controller_right",
    }
}

/// The touchscreen controller of a side, as the model of the cockpit calls it.
const fn touch_controller(side: Side) -> &'static str {
    match side {
        Side::Left => "controller_pedestal_left",
        Side::Right => "controller_pedestal_right",
    }
}

impl Hand {
    /// What the simulator hears of it.
    ///
    /// The keyboard has one knob for the altimeter setting, which is the one on the left. Its key for the
    /// pressure of the field is the push of that: the crew hears the pressure by radio, and the push sets what
    /// it has prepared.
    fn control(self) -> PanelControl {
        match self {
            Self::Heading => {
                PanelControl::knob(GUIDANCE, "heading", "HDG").used_as(PanelUse::Heading)
            }
            Self::HeadingPush => PanelControl::key(GUIDANCE, "heading_push", "HDG PUSH SYNC")
                .used_as(PanelUse::HeadingSync),
            Self::AltitudePush => PanelControl::key(GUIDANCE, "altitude_push", "ALT PUSH FINE"),
            Self::Altitude => PanelControl::knob(GUIDANCE, "altitude", "ALT"),
            Self::Setting(side) => {
                let knob = PanelControl::knob(display_controller(side), "baro", "BARO");
                match side {
                    Side::Left => knob.used_as(PanelUse::Baro),
                    Side::Right => knob,
                }
            }
            Self::SettingPush(side) => {
                let unit = display_controller(side);
                let push = PanelControl::key(unit, "baro_push", "BARO PUSH STD");
                match side {
                    Side::Left => push.used_as(PanelUse::BaroLocal),
                    Side::Right => push,
                }
            }
            Self::Entry(side, Knob::Large) => {
                PanelControl::knob(touch_controller(side), "right_outer", "PLACE")
            }
            Self::Entry(side, Knob::Small) => {
                PanelControl::knob(touch_controller(side), "right_inner", "DIGIT")
            }
            Self::EntryPush(side) => {
                PanelControl::key(touch_controller(side), "right_inner_push", "PUSH ENTER")
            }
            Self::Joystick(side) => PanelControl::knob(touch_controller(side), "joystick", "RANGE"),
        }
    }
}

/// What this deck brings into the cockpit, in the order in which [`Controls::acts`] reads it.
pub(crate) fn controls() -> impl Iterator<Item = PanelControl> {
    HANDS.into_iter().map(Hand::control)
}

/// How the controls stood at the last step. A copy goes on from there.
#[derive(Debug, Clone, Default)]
pub(crate) struct Controls([Stood; HANDS.len()]);

/// How one of them stood: a knob has turned, a push is in or not.
#[derive(Debug, Clone, Copy, Default)]
struct Stood {
    turned: StepsTurned,
    is_in: bool,
}

impl Controls {
    /// What the crew has done since the last step, when the control at each place is told as `read` says.
    pub(crate) fn acts(&mut self, read: impl Fn(usize) -> Option<f64>) -> Vec<Act> {
        let mut acts = Vec::new();
        let mut held = false;
        for (place, (hand, stood)) in HANDS.into_iter().zip(&mut self.0).enumerate() {
            let told = read(place);
            match hand {
                Hand::Heading => acts.extend(stood.turn(told).map(Act::TurnHeading)),
                Hand::HeadingPush => acts.extend(stood.push(told).then_some(Act::TakeHeading)),
                Hand::AltitudePush => {
                    // The last click counts as fine too when the hand goes in the same step.
                    let was_in = stood.is_in;
                    held = stood.push(told) || was_in;
                }
                Hand::Altitude => {
                    let turn = |clicks| Act::TurnAltitude { clicks, held };
                    acts.extend(stood.turn(told).map(turn));
                }
                Hand::Setting(side) => {
                    acts.extend(
                        stood
                            .turn(told)
                            .map(|clicks| Act::TurnSetting(side, clicks)),
                    );
                }
                Hand::SettingPush(side) => {
                    acts.extend(stood.push(told).then_some(Act::PushSetting(side)));
                }
                Hand::Entry(side, knob) => {
                    let turn = |clicks| Act::TurnEntry(side, knob, clicks);
                    acts.extend(stood.turn(told).map(turn));
                }
                Hand::EntryPush(side) => {
                    let enter = Act::Touch(side, Button::Enter);
                    acts.extend(stood.push(told).then_some(enter));
                }
                Hand::Joystick(side) => {
                    let turn = |clicks| Act::TurnJoystick(side, clicks);
                    acts.extend(stood.turn(told).map(turn));
                }
            }
        }
        acts
    }
}

impl Stood {
    /// By how many clicks the knob was turned, if it was. No hand turns it by more than an [`i8`] holds from
    /// one step to the next.
    fn turn(&mut self, told: Option<f64>) -> Option<i8> {
        let most = i32::from(i8::MAX);
        let clicks = self.turned.since_last(told).clamp(-most, most);
        i8::try_from(clicks).ok().filter(|clicks| *clicks != 0)
    }

    /// Whether it was pushed. It does so once, however long it is held in.
    fn push(&mut self, told: Option<f64>) -> bool {
        let was_in = self.is_in;
        // The places of the states `out` and `in`.
        self.is_in = told.is_some_and(|place| place > 0.5);
        self.is_in && !was_in
    }
}

#[cfg(test)]
mod tests;
