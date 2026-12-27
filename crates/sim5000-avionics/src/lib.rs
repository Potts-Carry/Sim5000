// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What this flight deck adds to the shared avionics core.
//!
//! Pure logic. It knows no simulator, screen, file, network or clock, allocates nothing, and every
//! loop in it has a limit. Time comes in from the caller, so equal inputs give equal outputs.
#![no_std]

mod airspeed_trend;
mod altitude_knob;
pub mod controller;
pub mod crew;
pub mod dial;
pub mod flight;
pub mod integrity;
pub mod map;
pub mod messages;
pub mod minimums;
pub mod multi_function;
pub mod panes;
pub mod reading;
pub mod rolling;
pub mod scales;
pub mod screens;
pub mod softkeys;
pub mod speed_bugs;
pub mod strip;
pub mod table;
pub mod timer;
pub mod unit;
pub mod units;
