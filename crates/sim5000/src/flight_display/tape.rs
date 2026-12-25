// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the tapes of airspeed and altitude have in common.

use sim_glass::{Canvas, Point, Rect, Text, polar, pt};

use super::MIDDLE;
use crate::colours::{BLACK, FILM, TAPE_EDGE, WHITE};

/// Radius of the outer corners of a tape and of the boxes at its ends.
const CORNER: f32 = 18.0;
/// Steps in which such a corner goes round.
const STEPS: u8 = 6;

/// The side of a tape that is away from the middle of the screen, where its corners are round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Outer {
    /// That of the airspeed.
    Left,
    /// That of the altitude.
    Right,
}

/// The corners of a tape or of a box at its end. The outer ones are round at the top and at the foot
/// where `round` says so.
pub(super) fn plate(rect: Rect, outer: Outer, round: [bool; 2]) -> Vec<Point> {
    let quarter = std::f32::consts::FRAC_PI_2;
    let corner = |down: bool| {
        let y = if down {
            rect.bottom() - CORNER
        } else {
            rect.y + CORNER
        };
        let from = if down { 2.0 } else { 3.0 };
        (0..=STEPS).map(move |step| {
            let turned = (from + f32::from(step) / f32::from(STEPS)) * quarter;
            polar(pt(rect.x + CORNER, y), CORNER, turned)
        })
    };
    let [top, foot] = round;
    let mut out = vec![pt(rect.right(), rect.y), pt(rect.right(), rect.bottom())];
    if foot {
        out.extend(corner(true));
    } else {
        out.push(pt(rect.x, rect.bottom()));
    }
    if top {
        out.extend(corner(false));
    } else {
        out.push(pt(rect.x, rect.y));
    }
    if outer == Outer::Right {
        for at in &mut out {
            at.x = rect.x + rect.right() - at.x;
        }
    }
    out
}

/// The film of a tape over sky and ground, with its edge.
pub(super) fn film(canvas: &mut Canvas<'_>, corners: &[Point]) {
    canvas.polygon(corners, FILM);
    canvas.outline(corners, 1.0, TAPE_EDGE);
}

/// The box of a pointer.
pub(super) fn pointer(canvas: &mut Canvas<'_>, corners: &[Point]) {
    canvas.edged_polygon(corners, BLACK, 2.0, WHITE);
}

/// From one of the higher figures of a pointer to the next. At rest its neighbours are out of the window.
pub(super) const HIGHER: f32 = 52.0;

/// A window in which figures roll past [`MIDDLE`].
#[derive(Debug, Clone, Copy)]
pub(super) struct Window {
    /// What is seen of them.
    pub(super) part: Rect,
    /// The middle of the figures, across.
    pub(super) x: f32,
    /// From one figure to the next.
    pub(super) pitch: f32,
    /// The letters.
    pub(super) style: Text,
}

impl Window {
    /// Draws each figure as many of them above the middle as it says.
    pub(super) fn roll(
        &self,
        canvas: &mut Canvas<'_>,
        figures: impl Iterator<Item = (String, f64)>,
    ) {
        canvas.clipped(self.part, |canvas| {
            for (figure, above) in figures {
                let y = MIDDLE - above as f32 * self.pitch;
                // Farther out nothing of it is in the window.
                if y > self.part.y - self.pitch && y < self.part.bottom() + self.pitch {
                    canvas.text(pt(self.x, y), self.style, &figure);
                }
            }
        });
    }
}
