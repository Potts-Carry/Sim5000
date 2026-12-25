// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Rolling figures: which stand in the window of a counter, and how far each is from its middle.
//!
//! Greater values come from above, so below zero the figures go the other way round. A distance counts
//! in figures: 1 is where the next greater value stands when this one is in the middle.

/// The largest number that a counter shows.
const MOST: f64 = 999_999.0;

/// A figure and how far above the middle of the window it stands.
pub type Placed = (u8, f64);

/// The lowest wheel, which turns all the time. It has `figures` figures, one for each `step` of the
/// value: with 5 of them and steps of 20 the figure 3 stands for 60. The lowest place comes first.
pub fn lowest(value: f64, step: f64, figures: u8) -> [Placed; 4] {
    let turned = (value / step).clamp(-MOST, MOST);
    let below = turned as i32;
    let below = if f64::from(below) > turned {
        below.saturating_sub(1)
    } else {
        below
    };
    [-1, 0, 1, 2].map(|more| {
        let place = below.saturating_add(more);
        let figure = place.unsigned_abs().checked_rem(u32::from(figures));
        (figure.unwrap_or_default() as u8, f64::from(place) - turned)
    })
}

/// The wheel that counts in tens of whatever `weight` makes of them: the figure of the hundreds has the
/// weight 100. It turns only while the lowest wheel, with its steps of `step`, goes from its last figure
/// to zero. A zero before the first figure of the number is `None`.
pub fn higher(value: f64, weight: f64, step: f64) -> [(Option<u8>, f64); 2] {
    let turned = (value.abs() / weight).min(MOST);
    let whole = turned as u32;
    let last = step / weight;
    let next = ((turned - f64::from(whole) - (1.0 - last)) / last).max(0.0);
    let up = if value < 0.0 { -1.0 } else { 1.0 };
    [(whole, -next), (whole.saturating_add(1), 1.0 - next)].map(|(number, above)| {
        let figure = (number > 0).then_some(number % 10);
        (figure.map(|figure| figure as u8), above * up)
    })
}

#[cfg(test)]
mod tests;
