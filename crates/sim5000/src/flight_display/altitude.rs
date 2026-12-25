// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The tape of the altitude at the right, its pointer, and the altimeter setting below it.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-2-59, #fig-2-62, #fig-2-14 and #fig-2-1, to
//! about a unit. What is assumed says so.

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim5000_avionics::flight::{Flight, Setting};
use sim5000_avionics::rolling::{higher, lowest};
use sim5000_avionics::scales::{Mark, Scale};

use super::missing::{self, Missing};
use super::tape::{HIGHER, Outer, Window, film, plate, pointer};
use super::{MIDDLE, Scales};
use crate::colours::{BLACK, CYAN, TAPE_FIGURE, WHITE};

/// All of it.
pub(super) const WHOLE: Rect = Rect::new(1318.5, 156.5, 158.5, 550.5);
/// The tape between the boxes at its two ends.
const TAPE: Rect = Rect::new(1318.5, 156.5, 158.5, 506.0);
/// The box of the altimeter setting.
const SETTING: Rect = Rect::new(1318.5, 662.5, 158.5, 44.5);
/// Units for a foot.
const FOOT: f32 = 0.466;
/// The part of the pointer with the hundreds and what is above them.
const STILL: Rect = Rect::new(1337.0, 377.0, 85.0, 66.0);
/// The part of the pointer in which the last two figures roll.
const DRUM: Rect = Rect::new(1422.0, 359.0, 51.0, 101.5);
/// Middle of the figure of the hundreds, and from one figure to the next.
const HUNDREDS: f32 = 1407.0;
const FIGURE: f32 = 27.0;
/// Right end of the figures of the tape: 02537-03a#fig-2-1 and #fig-2-12, where they have five digits.
const LABELS: f32 = 1464.0;
/// Their height. It is a unit less than in the original, whose figures are narrower: five of them have to
/// stay clear of the long ticks.
const LABEL_HEIGHT: f32 = 25.0;
/// Right ends of the long ticks and of the short ones.
const LONG: f32 = 1353.0;
const SHORT: f32 = 1344.0;
/// Feet for a step of the last two figures.
const STEP: f64 = 20.0;

/// The greatest altitude, above or below zero, for which the pointer has figures.
const GREATEST: f64 = 99_980.0;

/// Draws the altitude, or what stands in its place, and the altimeter setting.
pub(super) fn draw(canvas: &mut Canvas<'_>, scales: &Scales, flight: &Flight) {
    canvas.layer(LayerId::Tapes);
    // Beyond this the first figure would be missing, and what is left would look like an altitude.
    let altitude = flight.altitude_ft.valid();
    if let Some(altitude) = altitude.filter(|altitude| altitude.abs() <= GREATEST) {
        film(canvas, &plate(TAPE, Outer::Right, [true, false]));
        canvas.clipped(TAPE, |canvas| scale(canvas, scales, altitude as f32));
        number(canvas, altitude);
    } else {
        without(canvas, scales);
    }
    setting(canvas, flight.setting);
}

/// The crossed-out tape, a plain field without the edge of the tape: 02537-03a#s1-3-annunciations.
/// Its ticks stand where they do at a full five hundred feet, with a long one in
/// the middle.
fn without(canvas: &mut Canvas<'_>, scales: &Scales) {
    let look = Missing::Red;
    look.field(canvas, TAPE);
    let half = TAPE.h / 2.0 / FOOT;
    canvas.clipped(TAPE, |canvas| {
        ticks(canvas, scales, 0.0, [-half, half], look.over(WHITE));
    });
    look.cross(canvas, TAPE);
    missing::on_tape(canvas, pt(1385.0, 455.0), "ALT");
}

/// The ticks of the part `view` while the pointer is at `altitude`.
fn ticks(canvas: &mut Canvas<'_>, scales: &Scales, altitude: f32, view: [f32; 2], colour: Rgba8) {
    scales.ticks(Scale::Altitude, view, |value, mark| {
        let (end, width) = if mark == Mark::Major {
            (LONG, 4.7)
        } else {
            (SHORT, 3.0)
        };
        let y = height(altitude, value);
        canvas.line(pt(1321.0, y), pt(end, y), width, colour);
    });
}

/// Where `value` stands while the pointer is at `altitude`.
fn height(altitude: f32, value: f32) -> f32 {
    MIDDLE + (altitude - value) * FOOT
}

fn scale(canvas: &mut Canvas<'_>, scales: &Scales, altitude: f32) {
    let half = scales.altitude_view / 2.0;
    let view = [altitude - half, altitude + half];
    ticks(canvas, scales, altitude, view, WHITE);
    let style = Text::new(FaceId::Flight, LABEL_HEIGHT, TAPE_FIGURE).right();
    for marks in scales.of(Scale::Altitude, Mark::Label) {
        for value in marks.between(view[0], view[1]) {
            let at = pt(LABELS, height(altitude, value));
            canvas.text(at, style, &format!("{value}"));
        }
    }
}

fn number(canvas: &mut Canvas<'_>, altitude: f64) {
    let (left, right) = (STILL.x, DRUM.right());
    pointer(
        canvas,
        &[
            pt(left, STILL.y),
            pt(DRUM.x, STILL.y),
            pt(DRUM.x, DRUM.y),
            pt(right, DRUM.y),
            pt(right, DRUM.bottom()),
            pt(DRUM.x, DRUM.bottom()),
            pt(DRUM.x, STILL.bottom()),
            pt(left, STILL.bottom()),
            pt(left, MIDDLE + 13.0),
            pt(left - 13.0, MIDDLE),
            pt(left, MIDDLE - 13.0),
        ],
    );
    let last = lowest(altitude, STEP, 5).into_iter();
    let last = last.map(|(figure, above)| (format!("{:02}", u32::from(figure) * 20), above));
    let drum = Window {
        part: DRUM,
        x: DRUM.centre().x,
        pitch: 42.5,
        style: Text::new(FaceId::Flight, 27.0, WHITE),
    };
    drum.roll(canvas, last);
    let window = |place: f32| Window {
        part: STILL,
        x: HUNDREDS - place * FIGURE,
        pitch: HIGHER,
        style: Text::new(FaceId::Flight, 33.3, WHITE),
    };
    let mut free = 0.0;
    for (place, weight) in [(0.0, 100.0), (1.0, 1_000.0), (2.0, 10_000.0)] {
        let figures = higher(altitude, weight, STEP).into_iter();
        let figures = figures.filter_map(|(figure, above)| Some((figure?.to_string(), above)));
        window(place).roll(canvas, figures);
        // The next figure begins to roll in with the last step before it.
        if altitude.abs() > weight - STEP {
            free = place + 1.0;
        }
    }
    // Assumed: the original shows no altitude below zero. The sign stands before the first figure.
    if altitude < 0.0 {
        window(free).roll(canvas, [("-".to_owned(), 0.0)].into_iter());
    }
}

/// The box with the altimeter setting, which stands in its middle: 02537-03a#fig-2-12 and #fig-2-59. Its
/// unit has smaller letters. Assumed: one that is not known has dashes, as a selected altitude has in
/// #fig-2-62.
fn setting(canvas: &mut Canvas<'_>, setting: Option<Setting>) {
    canvas.polygon(&plate(SETTING, Outer::Right, [false, true]), BLACK);
    let words = setting.map_or_else(|| "----".to_owned(), |setting| setting.to_string());
    let large = Text::new(FaceId::Flight, 21.7, CYAN);
    let unit = words.find(char::is_alphabetic).filter(|unit| *unit > 0);
    let at = pt(SETTING.centre().x, 686.0);
    match unit.and_then(|unit| words.split_at_checked(unit)) {
        Some((figures, unit)) => {
            canvas.runs(
                at,
                Align::Centre,
                &[(large, figures), (large.sized(15.5), unit)],
            );
        }
        // Assumed: as high as the figures otherwise, but no wider than the box.
        None => canvas.text_within(at, large, SETTING.w - 20.0, &words),
    }
}

#[cfg(test)]
mod tests;
