// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the map of the multi-function display is told.

use sim5000_avionics::map::Told;
use sim5000_avionics::reading::Reading;

use crate::flight::{heading, shown, track};
use crate::sensed::{Sensed, Sources};

/// What the units say to the map: each value from the left side, and from the right one when the left has none.
/// Basis of that order: assumed. A position counts as soon as a receiver has one.
pub(crate) fn heard(sensed: &Sensed) -> Told {
    let now = sensed.now;
    let either = |value: &dyn Fn(&Sources) -> Reading<f64>| {
        let left = value(&sensed.left);
        if left.valid().is_some() {
            left
        } else {
            value(&sensed.right)
        }
    };
    let has_position = |side: &Sources| {
        let position = side.position.map(|message| message.read_at(now));
        position.is_some_and(|position| position.place().is_some())
    };
    Told {
        has_position: has_position(&sensed.left) || has_position(&sensed.right),
        heading_deg: either(&|side| heading(now, side)),
        track_deg: either(&|side| track(now, side)),
        east_deg: either(&|side| {
            let variation = side.variation.map(|message| message.read_at(now).east);
            variation.map_or(Reading::NO_DATA, shown)
        }),
        airspeed_kt: either(&|side| {
            let air = side.air.map(|message| message.read_at(now));
            air.map_or(Reading::NO_DATA, |air| shown(air.airspeed))
        }),
    }
}

#[cfg(test)]
mod tests;
