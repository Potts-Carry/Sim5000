// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! This flight deck in the cockpit that the simulator draws.
//!
//! A program that installs it gives the simulator a [`Maker`] and a [`Panel`]. The maker switches a [`Set`]
//! on, which the simulator steps, copies and takes back with the flight. Everything that the deck knows and
//! shows is in the set. The panel only draws it and can be thrown away at any time.
//!
//! So far both flight displays are there, each with the attitude reference, the air data unit and the
//! satellite receiver of its side. The other screens are dark. Neither display can take the units of the
//! other side yet, and nothing compares the two.
//!
//! It is not for a browser, where nobody can wait for the picture of a frame, and it shows no map: cameras
//! aboard see the cockpit, and what they see is recorded.

mod deck;
mod flight;
mod glass;
mod maker;
mod panel;
mod sensed;
mod set;

pub use maker::{Maker, Supply};
pub use panel::Panel;
pub use set::Set;
