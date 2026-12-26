// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The buttons of the communication bar: two dark plates in one frame, one above the other, with light from
//! above on each.

use sim_glass::{Canvas, Point, Rect, Rgba8, Theme, pt};

/// The dark frame, and the light line round it and between its plates.
const FRAME: Rgba8 = Rgba8::rgb(35, 40, 43);
const EDGE: Rgba8 = Rgba8::rgb(94, 122, 138);
/// A plate at its upper edge and below the light.
const LIT: Rgba8 = Rgba8::rgb(74, 105, 126);
const DARK: Rgba8 = Rgba8::rgb(38, 43, 46);
/// How far down the light goes, and the strips in which it fades.
const LIGHT: f32 = 24.0;
const STRIPS: u8 = 8;
/// From the frame to a plate.
const RIM: f32 = 5.0;

/// How the line runs that parts the two plates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Parted {
    /// Straight across.
    Level,
    /// The lower plate rises in the middle.
    Arch,
    /// The upper plate goes down in the middle, round the arrow that says that the two change places.
    Notch,
}

impl Parted {
    /// The line from left to right across `frame`.
    fn line(self, frame: Rect) -> Vec<Point> {
        /// Steps in which a bend is drawn.
        const STEPS: u8 = 12;
        let middle = frame.centre().x;
        // Half its width, the line beside it, and how far it goes down from there.
        let (half, beside, down) = match self {
            Self::Level => return vec![pt(frame.x, 61.5), pt(frame.right(), 61.5)],
            Self::Arch => (frame.w / 2.0, 63.0, -8.0),
            Self::Notch => (20.5, 62.5, 11.0),
        };
        let bend = (0..=STEPS).map(|step| {
            let across = f32::from(step) / f32::from(STEPS) * 2.0 - 1.0;
            let depth = 1.0 - across * across;
            pt(middle + across * half, beside + down * depth)
        });
        let mut line = vec![pt(frame.x, beside)];
        line.extend(bend);
        line.push(pt(frame.right(), beside));
        line
    }
}

/// Draws the two plates of `frame`.
pub(super) fn draw(canvas: &mut Canvas<'_>, frame: Rect, parted: Parted) {
    canvas.rounded(frame, 5.0, Some(FRAME), Some((1.5, EDGE)));
    let inside = frame.inset(RIM);
    let line = parted.line(inside);
    let upper = corners(inside.y, &line);
    let lower = corners(inside.bottom(), &line);
    // Light falls on the lower plate from the highest place of its edge.
    let highest = line.iter().fold(f32::MAX, |top, at| top.min(at.y));
    lit(
        canvas,
        &lower,
        Rect::new(inside.x, highest, inside.w, inside.bottom() - highest),
    );
    let lowest = line.iter().fold(f32::MIN, |foot, at| foot.max(at.y));
    lit(
        canvas,
        &upper,
        Rect::new(inside.x, inside.y, inside.w, lowest - inside.y),
    );
    canvas.path(&line, 3.0, FRAME);
    canvas.path(&line, 1.0, EDGE);
}

/// The corners of the plate between `edge` and the parting line.
fn corners(edge: f32, line: &[Point]) -> Vec<Point> {
    let ends = [line.last(), line.first()];
    let ends = ends.into_iter().flatten().map(|at| pt(at.x, edge));
    line.iter().copied().chain(ends).collect()
}

/// Fills `shape`, which lies in `around`, with light from above.
fn lit(canvas: &mut Canvas<'_>, shape: &[Point], around: Rect) {
    canvas.polygon(shape, DARK);
    let high = LIGHT / f32::from(STRIPS);
    for strip in 0..STRIPS {
        let far = f32::from(strip) / f32::from(STRIPS);
        let colour = Theme::mix(LIT, DARK, 1.0 - (1.0 - far) * (1.0 - far));
        let window = Rect::new(around.x, around.y + LIGHT * far, around.w, high);
        canvas.clipped(window, |canvas| canvas.polygon(shape, colour));
    }
}
