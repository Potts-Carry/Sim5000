// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The bugs of the takeoff and landing speeds, at the right of the airspeed tape.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-2-2 and #fig-2-3, to about a unit.

use sim_glass::{Canvas, FaceId, Rect, Text, pt};
use sim5000_avionics::speed_bugs::Speed;

use crate::colours::{BLACK, CYAN};

/// Where the tip of a bug, its body and its letters begin, across.
const TIP: f32 = 608.0;
const BODY: f32 = 617.0;
const LETTERS: f32 = 620.0;
/// What the body has beyond the letters, and half of its height.
const MARGIN: f32 = 5.0;
const HALF: f32 = 14.5;
/// The height of the letters.
const SIZE: f32 = 17.5;

/// The room of the bugs beside the part of the tape from `top` on, `height` high.
pub(super) const fn room(top: f32, height: f32) -> Rect {
    Rect::new(TIP, top, 70.0, height)
}

/// Draws the bug of `speed` at the height `y`.
pub(super) fn draw(canvas: &mut Canvas<'_>, y: f32, speed: Speed) {
    let style = Text::new(FaceId::Flight, SIZE, CYAN).left();
    let label = speed.label();
    let end = LETTERS + canvas.width(style, label) + MARGIN;
    let plate = [
        pt(TIP, y),
        pt(BODY, y - HALF),
        pt(end, y - HALF),
        pt(end, y + HALF),
        pt(BODY, y + HALF),
    ];
    canvas.polygon(&plate, BLACK);
    canvas.text(pt(LETTERS, y), style, label);
}

#[cfg(test)]
mod tests;
