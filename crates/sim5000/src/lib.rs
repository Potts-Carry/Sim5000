// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the screens of this flight deck show.
//!
//! A page is drawn once, in units of the original screen, and a host shows it at any size of the
//! same shape. Nothing here knows a simulator, a window, a file or a clock.

mod colours;
mod controller;
mod engine_strip;
mod error;
mod flight_display;
mod map_pane;
mod missing;
mod multi_function_display;
#[cfg(test)]
mod seen;
mod symbol;

pub use controller::ControllerScreen;
pub use error::DisplayError;
pub use flight_display::{FlightDisplay, Instrument, Picture};
pub use multi_function_display::MultiFunctionDisplay;
