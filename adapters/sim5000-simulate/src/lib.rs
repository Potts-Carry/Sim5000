// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! This flight deck in the cockpit that the simulator draws.
//!
//! A program that installs it gives the simulator a [`Maker`] and a [`Panel`]. The maker switches a [`Set`]
//! on, which the simulator steps, copies and takes back with the flight. Everything that the deck knows and
//! shows is in the set. The panel only draws it and can be thrown away at any time.
//!
//! So far both flight displays are there, each with the attitude reference, the air data unit and the
//! satellite receiver of its side, the engine indications on the multi-function display, and the
//! communication bar on the two touchscreen controllers of the pedestal. The other screens are dark. Both
//! flight displays take the receiver that works when the other one gives nothing. The simulator has no key
//! yet with which the crew would choose the other units, and nothing compares the two sides.
//!
//! The bar shows the transponder, which stands by until the crew sets it on a controller. The radios are
//! crossed out: the simulator does not tell on which frequencies the crew talks.
//!
//! The system messages can be opened on either controller, and both flight displays have the sign for a new
//! one. The controller of each side works the timer of the flight display on its side.
//! Either of them sets the minimum altitude and the bugs of the takeoff and landing speeds, which are those of
//! the whole deck.
//!
//! Of the knobs in the cockpit those for the selected heading, the selected altitude and the two altimeter
//! settings work, with the mouse and, as far as the simulator has keys for them, from the keyboard.
//!
//! It is not for a browser, where nobody can wait for the picture of a frame, and it shows no map: cameras
//! aboard see the cockpit, and what they see is recorded.

mod controller;
mod controls;
mod deck;
mod engines;
mod flight;
mod glass;
mod maker;
mod map;
mod panel;
mod sensed;
mod set;

pub use maker::{Maker, Supply};
pub use panel::Panel;
pub use set::Set;
