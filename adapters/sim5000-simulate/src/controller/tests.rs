// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::transponder::Working;
use sim5000_avionics::crew::Side;

use super::*;
use crate::Set;
use crate::set::tests::fly;

fn known(set: &Set, side: Side) -> Controller {
    *set.controller(side).unwrap().unit
}

#[test]
fn both_controllers_know_the_transponder_of_the_set() {
    let mut set = Set::switched_on(&[], [None; 5]);
    fly(&mut set, 3);
    for side in [Side::Left, Side::Right] {
        let known = known(&set, side);
        assert_eq!(known.works_on, Display::MultiFunction);
        let told = known.communication.transponder;
        assert_eq!(told.code.known(), Some(Code::VISUAL));
        assert_eq!(told.mode.known(), Some(Mode::Standby));
        assert_eq!(told.working.known(), Some(Working::Standby));
        assert_eq!(told.replying.known(), Some(false));
    }
}

/// No frequency is made up while the simulator has none for talking.
#[test]
fn nothing_is_said_of_the_radios() {
    let mut set = Set::switched_on(&[], [None; 5]);
    fly(&mut set, 3);
    let told = known(&set, Side::Left).communication;
    assert_eq!(told.radios, Communication::UNKNOWN.radios);
    assert_eq!(
        (told.microphone, told.heard, told.tuned),
        (None, None, None)
    );
}
