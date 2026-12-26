// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The trends of the airspeed and of the altitude: a line along the tape, from the tip of the pointer to what
//! is expected in six seconds.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-2-3 and #fig-2-14, to about half a unit.

use sim_glass::{Canvas, Rect};

use super::MIDDLE;
use crate::colours::{MAGENTA, WHITE};

/// The width of the line, and that of its edge.
pub(super) const WIDTH: f32 = 9.0;
const EDGE: f32 = 1.2;

/// The minutes in six seconds.
const MINUTES: f64 = 6.0 / 60.0;
/// The slowest climb that has a line, the smallest step of the vertical speed in figures. Basis: assumed.
const LEAST_FPM: f64 = 50.0;

/// How many feet higher the aircraft will be at this vertical speed. None when the altitude stays.
pub(super) fn climb(rate_fpm: f64) -> Option<f64> {
    (rate_fpm.abs() >= LEAST_FPM).then_some(rate_fpm * MINUTES)
}

/// Draws the line on the tape, with its left edge at `x`, from the pointer to the height `to`. One that
/// would leave the tape ends there.
pub(super) fn draw(canvas: &mut Canvas<'_>, tape: Rect, x: f32, to: f32) {
    let to = to.clamp(tape.y - 5000.0, tape.bottom() + 5000.0);
    let line = Rect::new(x, MIDDLE.min(to), WIDTH, (MIDDLE - to).abs());
    canvas.fill(line, MAGENTA);
    canvas.frame(line, EDGE, WHITE);
}

#[cfg(test)]
mod tests;
