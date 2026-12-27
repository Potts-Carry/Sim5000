// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a touchscreen controller is told in the simulator.

use avionics_base::readings::Transponder;
use avionics_base::transponder::{Code, Mode};
use sim5000_avionics::controller::{Communication, Controller};
use sim5000_avionics::crew::Side;
use sim5000_avionics::screens::Display;

use crate::sensed::Sensed;

/// How the transponder is set when the set gets its power: to the code of flight by visual rules, and
/// silent. The crew changes both on a controller. Basis: assumed.
pub(crate) const SQUAWK: (Code, Mode) = (Code::VISUAL, Mode::Standby);

/// The display that both controllers work on, as nobody can move the selector yet. Basis: assumed.
pub(crate) const WORKS_ON: Display = Display::MultiFunction;

/// The side whose controller has the one pane of Full Mode. The other cannot work on it. It is the left one, as
/// nobody can switch the modes yet. Basis: assumed.
pub(crate) const HAS_PANE: Side = Side::Left;

/// What each controller knows of what is `sensed`. The deck adds what it shows of the messages.
///
/// Nobody in the simulator says on which frequencies the crew talks, so nothing is said of the two radios
/// nor of what the crew hears, and the bar has them crossed out.
pub(crate) fn controller(sensed: &Sensed) -> Controller {
    let said = sensed.desk.transponder;
    let unknown = Communication::UNKNOWN;
    let transponder: Transponder =
        said.map_or(unknown.transponder, |said| said.read_at(sensed.now));
    Controller {
        communication: Communication {
            transponder,
            ..unknown
        },
        ..Controller::new(WORKS_ON)
    }
}

#[cfg(test)]
mod tests;
