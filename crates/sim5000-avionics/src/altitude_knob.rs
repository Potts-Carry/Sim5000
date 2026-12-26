// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The knob for the selected altitude, and where it stops: 02537-03a#s2-1-setting-the-selected-altitude.
//! The altitude itself and the alerter that watches how far away it is are those of the core.

use avionics_base::readings::Feet;
use avionics_systems::selected::{Clicks, SelectedAltitude};

/// What a click adds, feet.
const STEP_FT: i32 = 1_000;
/// What it adds while the knob is held down.
const FINE_STEP_FT: i32 = 100;
/// The lowest and the highest altitude that can be selected, feet: the range in which the original holds
/// one, 02537-03a#tab-7-4.
const RANGE_FT: [i32; 2] = [-1_000, 45_000];

/// Turns the knob by so many `clicks`, up above zero, `held` down or not, while the crew sees this `altitude`.
/// With a `minimum` in use, in feet, that is no whole hundred the knob stops there too.
pub(crate) fn turn(
    selected: &mut SelectedAltitude,
    clicks: i8,
    held: bool,
    altitude: Option<Feet>,
    minimum: Option<u16>,
) {
    if clicks == 0 {
        return;
    }
    // Where the core counts the first click from.
    let mut from = *selected;
    from.turn(by(0), [i32::MIN, i32::MAX], altitude);
    let from = from.feet().unwrap_or_default();
    let step = if held { FINE_STEP_FT } else { STEP_FT };
    let step = i32::from(clicks.signum()).saturating_mul(step);
    let minimum = minimum.map(i32::from);
    let to = (0..clicks.unsigned_abs()).fold(from, |from, _| next(from, step, minimum));
    selected.turn(by(to.saturating_sub(from)), RANGE_FT, altitude);
}

/// All clicks of a hand together, which add so many feet.
const fn by(feet: i32) -> Clicks {
    Clicks {
        clicks: 1,
        each_ft: feet,
    }
}

/// Where one click leads from here. The steps go by whole hundreds. A minimum between two of them is a stop on
/// the way, and the next click goes on from the hundred before it. Basis of that: assumed.
fn next(from: i32, step: i32, minimum: Option<i32>) -> i32 {
    let beyond = from.rem_euclid(FINE_STEP_FT);
    let mut whole = from.saturating_sub(beyond);
    if step < 0 && beyond > 100 {
        whole = whole.saturating_add(FINE_STEP_FT);
    }
    let to = whole.saturating_add(step);
    let on_the_way = |stop: &i32| from.min(to) < *stop && *stop < from.max(to);
    minimum
        .filter(|stop| stop.rem_euclid(FINE_STEP_FT) != 0)
        .filter(on_the_way)
        .unwrap_or(to)
}

#[cfg(test)]
mod tests;
