// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeSet;

use sim_avionics_bay::{InstalledAvionics, PanelControlKind, Signal};
use sim5000_avionics::flight::Flight;

use super::*;
use crate::flight::tests::{AIR, LIES, measured, sim};
use crate::sensed::step_with;
use crate::{Set, Supply};

/// What each of the controls is told to be: the clicks of a knob, and whether a push is in.
#[derive(Clone, Copy, Default)]
struct Cockpit([f64; HANDS.len()]);

impl Cockpit {
    fn put(&mut self, id: &str, stands: f64) {
        let place = controls().position(|control| control.id() == id).unwrap();
        self.0[place] = stands;
    }
}

/// A set in an aircraft that tells a voltage before the set's own controls, which need not stand first.
struct Flown {
    set: Set,
    cockpit: Cockpit,
    millis: u64,
}

impl Flown {
    fn new() -> Self {
        let supply = Supply {
            signal: "made_up.for_a_test".to_owned(),
            least_v: 18.0,
        };
        let volts = Signal::quantity(&supply.signal, "V");
        let own = controls().map(|control| control.signal());
        let told: Vec<Signal> = [Signal::quantity("made_up.other", "V"), volts]
            .into_iter()
            .chain(own)
            .collect();
        let supplies = [Some(&supply), None, None, None, None];
        let mut flown = Self {
            set: Set::switched_on(&told, supplies),
            cockpit: Cockpit::default(),
            millis: 0,
        };
        assert!(flown.set.wanted().unwrap().untold().is_empty());
        flown.step();
        flown
    }

    /// Goes on by a step, and says what both displays know.
    fn step(&mut self) -> [Flight; 2] {
        self.millis += 20;
        let sides = [measured(self.millis, Some(LIES), Some(AIR)); 2];
        let own = self.cockpit.0.into_iter().map(Some);
        let signals: Vec<_> = [Some(3.0), Some(27.5)].into_iter().chain(own).collect();
        step_with(&mut self.set, sim(self.millis), sides, &signals);
        [Side::Left, Side::Right].map(|one| *self.set.flight_display(one).unwrap().unit.flight())
    }
}

#[test]
fn each_has_a_name_of_its_own() {
    let ids: Vec<_> = controls().map(|control| control.id()).collect();
    assert_eq!(
        ids,
        [
            "guidance_panel.heading",
            "guidance_panel.heading_push",
            "guidance_panel.altitude_push",
            "guidance_panel.altitude",
            "pfd_controller_left.baro",
            "pfd_controller_left.baro_push",
            "pfd_controller_right.baro",
            "pfd_controller_right.baro_push",
            "controller_pedestal_left.right_outer",
            "controller_pedestal_left.right_inner",
            "controller_pedestal_left.right_inner_push",
            "controller_pedestal_right.right_outer",
            "controller_pedestal_right.right_inner",
            "controller_pedestal_right.right_inner_push",
            "controller_pedestal_left.joystick",
            "controller_pedestal_right.joystick",
        ]
    );
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
}

/// A push is a key and the rest are knobs. Which is which decides how the simulator tells them.
#[test]
fn a_push_is_a_key_and_all_else_a_knob() {
    for control in controls() {
        let is_push = control.name.ends_with("_push");
        assert_eq!(
            control.kind == PanelControlKind::Key,
            is_push,
            "{control:?}"
        );
    }
}

/// No key of the keyboard is promised that the deck cannot serve: neither the autopilot nor a softkey.
#[test]
fn the_keyboard_finds_what_the_deck_can_do_and_nothing_else() {
    let used = controls().filter_map(|control| Some((control.used_as?, control.id())));
    let expected = [
        (PanelUse::Heading, "guidance_panel.heading"),
        (PanelUse::HeadingSync, "guidance_panel.heading_push"),
        (PanelUse::Baro, "pfd_controller_left.baro"),
        (PanelUse::BaroLocal, "pfd_controller_left.baro_push"),
    ];
    let expected = expected.map(|(used_as, id)| (used_as, id.to_owned()));
    assert_eq!(used.collect::<Vec<_>>(), expected);
}

/// What each control named is told to be.
type Hands = &'static [(&'static str, f64)];

/// Each on its own does to both displays what the act of the crew does.
#[test]
fn each_does_what_the_crew_does_with_it() {
    let turned = |clicks, held| Act::TurnAltitude { clicks, held };
    let cases: [(Hands, &[Act]); 11] = [
        (&[("guidance_panel.heading", 3.0)], &[Act::TurnHeading(3)]),
        (&[("guidance_panel.heading", -2.0)], &[Act::TurnHeading(-2)]),
        (&[("guidance_panel.heading_push", 1.0)], &[Act::TakeHeading]),
        (&[("guidance_panel.altitude", 2.0)], &[turned(2, false)]),
        (&[("guidance_panel.altitude_push", 1.0)], &[]),
        (
            &[
                ("guidance_panel.altitude_push", 1.0),
                ("guidance_panel.altitude", -2.0),
            ],
            &[turned(-2, true)],
        ),
        (
            &[("pfd_controller_left.baro", 1.0)],
            &[Act::TurnSetting(Side::Left, 1)],
        ),
        (
            &[("pfd_controller_right.baro", -4.0)],
            &[Act::TurnSetting(Side::Right, -4)],
        ),
        (
            &[("pfd_controller_left.baro_push", 1.0)],
            &[Act::PushSetting(Side::Left)],
        ),
        (
            &[("pfd_controller_right.baro_push", 1.0)],
            &[Act::PushSetting(Side::Right)],
        ),
        // The turn prepares a setting, and the push sets that one.
        (
            &[
                ("pfd_controller_right.baro", 5.0),
                ("pfd_controller_right.baro_push", 1.0),
            ],
            &[
                Act::TurnSetting(Side::Right, 5),
                Act::PushSetting(Side::Right),
            ],
        ),
    ];
    for (hands, acts) in cases {
        let [mut by_hand, mut by_act] = [Flown::new(), Flown::new()];
        // Apart, so that the side shows, and with something set that a push can change.
        for flown in [&mut by_hand, &mut by_act] {
            flown.set.act(Act::SyncSettings(false));
            for side in [Side::Left, Side::Right] {
                flown.set.act(Act::TurnSetting(side, 9));
                flown.set.act(Act::PushSetting(side));
            }
            flown.set.act(Act::TurnHeading(40));
            flown.set.act(turned(5, false));
        }
        let before = by_hand.step();
        assert_eq!(before, by_act.step());
        for (id, stands) in hands {
            by_hand.cockpit.put(id, *stands);
        }
        acts.iter().for_each(|act| by_act.set.act(*act));
        let after = by_hand.step();
        assert_eq!(after, by_act.step(), "{hands:?}");
        let still = Flown { ..by_act }.step();
        assert_eq!(by_hand.step(), still, "it acts once: {hands:?}");
        let selected = |[left, right]: [Flight; 2]| {
            [left, right].map(|one| {
                let settings = (one.setting, one.prepared_setting);
                (one.selected_heading_deg, one.selected_altitude, settings)
            })
        };
        let changed = selected(before) != selected(after);
        assert_eq!(changed, !acts.is_empty(), "{hands:?}");
    }
}

/// What [`Controls::acts`] makes of what is `told` of the altitude's push and of its knob, step by step.
fn altitude(told: &[(f64, f64)]) -> Vec<Vec<Act>> {
    let mut controls = Controls::default();
    let steps = told.iter().map(|&(push, knob)| {
        let mut cockpit = Cockpit::default();
        cockpit.put("guidance_panel.altitude_push", push);
        cockpit.put("guidance_panel.altitude", knob);
        controls.acts(|place| cockpit.0.get(place).copied())
    });
    steps.collect()
}

#[test]
fn the_altitude_goes_in_small_steps_only_while_its_knob_is_held() {
    let turned = |clicks, held| vec![Act::TurnAltitude { clicks, held }];
    let steps = [
        (0.0, 0.0),
        (0.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        // The hand turns once more and goes, all in one step.
        (0.0, 4.0),
        (0.0, 5.0),
    ];
    let expected = [
        vec![],
        turned(1, false),
        vec![],
        turned(2, true),
        turned(1, true),
        turned(1, false),
    ];
    assert_eq!(altitude(&steps), expected);
}

/// A knob counts from where it stands first, and what is turned while nobody tells it is not made up for.
#[test]
fn a_knob_that_is_not_told_does_nothing() {
    let mut controls = Controls::default();
    let mut heading = |told: Option<f64>| controls.acts(|place| told.filter(|_| place == 0));
    assert_eq!(heading(Some(7.0)), []);
    assert_eq!(heading(Some(8.0)), [Act::TurnHeading(1)]);
    assert_eq!(heading(None), []);
    assert_eq!(heading(Some(12.0)), []);
    assert_eq!(heading(Some(1_000.0)), [Act::TurnHeading(i8::MAX)]);
}

#[test]
fn a_push_acts_once_however_long_it_is_held() {
    let mut controls = Controls::default();
    let mut push = |stands: f64| controls.acts(|place| Some(if place == 1 { stands } else { 0.0 }));
    let done: Vec<_> = [0.0, 1.0, 1.0, 0.0, 1.0].map(&mut push).concat();
    assert_eq!(done, [Act::TakeHeading; 2]);
}

/// [3: SYS-090] [3: SYS-099]
#[test]
fn the_knobs_work_the_controller_above_them() {
    for (side, unit) in [
        (Side::Left, "controller_pedestal_left"),
        (Side::Right, "controller_pedestal_right"),
    ] {
        let mut controls = Controls::default();
        let mut cockpit = Cockpit::default();
        assert_eq!(controls.acts(|place| cockpit.0.get(place).copied()), []);
        for (control, stands) in [
            ("right_outer", -1.0),
            ("right_inner", 2.0),
            ("right_inner_push", 1.0),
            ("joystick", -3.0),
        ] {
            cockpit.put(&format!("{unit}.{control}"), stands);
        }
        let expected = [
            Act::TurnEntry(side, Knob::Large, -1),
            Act::TurnEntry(side, Knob::Small, 2),
            Act::Touch(side, Button::Enter),
            Act::TurnJoystick(side, -3),
        ];
        let acts = controls.acts(|place| cockpit.0.get(place).copied());
        assert_eq!(acts, expected);
    }
}

/// A flight that is taken back has the knobs as they stood then.
#[test]
fn a_copy_goes_on_from_where_the_controls_stood() {
    let mut flown = Flown::new();
    flown.cockpit.put("guidance_panel.heading", 2.0);
    flown.step();
    let kept = flown.set.clone();
    flown.cockpit.put("guidance_panel.heading", 5.0);
    let [went, _] = flown.step();
    flown.set = kept;
    flown.millis -= 20;
    let [goes, _] = flown.step();
    assert_eq!(went.selected_heading_deg, Some(5));
    assert_eq!(goes.selected_heading_deg, went.selected_heading_deg);
}
