// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The symbol of the aircraft, seen from above.

use sim_glass::{Canvas, Point, pt};

use crate::colours::WHITE;

/// Draws it with its middle at `at` and its nose `clockwise_rad` from straight up: measured in
/// 02537-03a#fig-2-31. The line across its nose is left out.
pub(crate) fn aircraft(canvas: &mut Canvas<'_>, at: Point, clockwise_rad: f32) {
    let body = [(0.9, -25.8), (2.9, -17.6), (2.9, 16.0), (1.6, 23.0)];
    let wings = [(2.9, -3.3), (30.7, 0.2), (30.7, 3.7), (2.9, 6.9)];
    let engines = [(7.1, 3.0), (7.1, 16.0)];
    let tail = [(1.6, 22.6), (11.1, 23.2), (11.1, 26.6)];
    canvas.placed(at, clockwise_rad, |canvas| {
        for half in [&body[..], &wings, &engines, &tail] {
            // The right half from the front to the back, and the left one back again.
            let right = half.iter().map(|(x, y)| pt(*x, *y));
            let left = half.iter().rev().map(|(x, y)| pt(-x, *y));
            canvas.polygon(&right.chain(left).collect::<Vec<Point>>(), WHITE);
        }
    });
}
