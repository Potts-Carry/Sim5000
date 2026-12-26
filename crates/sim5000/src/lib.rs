// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the screens of this flight deck show.
//!
//! A page is drawn once, in units of the original screen, and a host shows it at any size of the
//! same shape. Nothing here knows a simulator, a window, a file or a clock.

mod colours;
mod error;
mod flight_display;
mod missing;
#[cfg(test)]
mod seen;

pub use error::DisplayError;
pub use flight_display::{FlightDisplay, Instrument, Picture};
