// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Sky, ground and horizon behind everything, the scales of pitch and roll, and the symbol of the
//! aircraft.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-2-8, #fig-2-9 and #fig-2-1, to about a unit.
//! What is assumed says so.

use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Rgba8, Text, polar, pt};
use sim5000_avionics::flight::Flight;
use sim5000_avionics::scales::{Mark, Scale};

use super::{MIDDLE, SCREEN, Scales, TURN, angle, notices};
use crate::colours::{BEHIND, BLACK, GROUND, GROUND_FAR, SHADED, SKY, SKY_LOW, WHITE};
use crate::missing::{Missing, plate};

/// Where the nose points: the horizon passes here in level flight, and all of it turns about here.
const NOSE: Point = pt(960.0, MIDDLE);
/// Units for a degree of pitch.
const PITCH: f32 = 23.2;
/// Degrees from the horizon over which sky and ground change their colour.
const HAZE: f32 = 10.2;
/// Farther from [`NOSE`] than any corner of the screen.
const FAR: f32 = 1_300.0;
/// The part of the screen in which the pitch scale is seen. Its upper edge stays level in a bank and cuts
/// marks and figures: 02537-03a#fig-2-9, and #fig-2-8, where only the feet of a figure are left. That the
/// lower one does the same, just above the heading, is assumed.
const PITCH_WINDOW: Rect = Rect::new(0.0, 183.5, SCREEN.w, 392.0);
/// How far from [`NOSE`] a mark of the pitch scale and its figures can reach. Assumed: not to the arc of the
/// roll scale, so that neither cuts the other in a bank and the marks do not run over the tapes. No figure
/// shows a mark that would come that far.
const PITCH_REACH: f32 = ROLL - LINE;
/// Height of the figures of the pitch scale, and from the end of a mark to its figure.
const PITCH_FIGURE: f32 = 21.2;
const PITCH_GAP: f32 = 10.0;
/// The greatest pitch, straight up. The scale ends there and straight down.
const ZENITH: f32 = 90.0;
/// Radius of the arc of the roll scale.
const ROLL: f32 = 281.3;
/// Width of the horizon, of the roll scale and of its ticks.
const LINE: f32 = 3.0;
/// How far the slip bar goes for 1 g. Assumed: its own width for a tenth, since the original prints no
/// measure.
const SLIP: f32 = 460.0;
/// The farthest that the slip bar goes. Assumed: twice its width.
const SLIP_END: f32 = 92.0;

/// The field that is crossed out without an attitude: from tape to tape, over the heading. Its cross has
/// the slope of that in 02537-03a#s1-3-annunciations.
pub(super) const FIELD: Rect = Rect::new(602.0, 73.0, 716.5, 525.0);
/// The middles of the plates for bank and pitch: 02537-03a#fig-2-62.
const BANK_PLATE: Point = pt(1244.0, 138.5);
const PITCH_PLATE: Point = pt(1291.0, 138.5);

/// Draws the attitude, or what stands in its place.
pub(super) fn draw(canvas: &mut Canvas<'_>, scales: &Scales, flight: &Flight) {
    let pitch = angle(flight.pitch_deg, f64::from(ZENITH));
    let bank = angle(flight.bank_deg, TURN);
    let (Some(pitch), Some(bank)) = (pitch, bank) else {
        without(canvas, scales);
        // Both, also when one of the two is known: the pointer stands at zero whatever the bank is.
        plate(canvas, BANK_PLATE, "ROL");
        plate(canvas, PITCH_PLATE, "PIT");
        return;
    };
    // With the right wing down the horizon goes up at the right.
    let turned = -bank.to_radians();
    canvas.clipped(SCREEN, |canvas| {
        canvas.placed(NOSE, turned, |canvas| {
            canvas.layer(LayerId::Background);
            horizon(canvas, pitch * PITCH);
        });
    });
    canvas.clipped(PITCH_WINDOW, |canvas| {
        canvas.placed(NOSE, turned, |canvas| pitch_scale(canvas, scales, pitch));
    });
    roll_scale(canvas, scales, WHITE, notices::foot(flight));
    canvas.placed(NOSE, turned, |canvas| {
        roll_pointer(canvas, WHITE);
        if let Some(force) = flight.side_force_g.valid() {
            slip_bar(canvas, force as f32);
        }
    });
    canvas.layer(LayerId::Guidance);
    aircraft(canvas, |colour| colour);
}

/// The crossed-out field. What does not depend on the attitude stands in it, the pointer at zero.
fn without(canvas: &mut Canvas<'_>, scales: &Scales) {
    canvas.layer(LayerId::Attitude);
    let look = Missing::Red;
    look.field(canvas, FIELD);
    roll_scale(canvas, scales, look.over(WHITE), notices::WHOLE.y);
    canvas.placed(NOSE, 0.0, |canvas| roll_pointer(canvas, look.over(WHITE)));
    aircraft(canvas, |colour| look.over(colour));
    look.cross(canvas, FIELD);
}

/// Sky and ground round the origin, with the horizon `down` below it.
///
/// Not here yet: from about 34° up and 18° down on, all of the screen is sky or ground, and the original
/// keeps a band of the other one at its edge (02537-03a#s2-5-unusual-attitudes). No figure shows how
/// high that band is.
fn horizon(canvas: &mut Canvas<'_>, down: f32) {
    let across = |top: f32, bottom: f32| {
        let top = top.clamp(-FAR, FAR);
        Rect::new(-FAR, top, 2.0 * FAR, bottom.clamp(-FAR, FAR) - top)
    };
    let haze = HAZE * PITCH;
    let band = |top: f32| Rect::new(-FAR, top, 2.0 * FAR, haze);
    canvas.fill(across(-FAR, down), SKY);
    canvas.fill(across(down, FAR), GROUND);
    canvas.shade(band(down - haze), SKY, SKY_LOW);
    canvas.shade(band(down), GROUND_FAR, GROUND);
    canvas.line(pt(-FAR, down), pt(FAR, down), LINE, WHITE);
}

fn pitch_scale(canvas: &mut Canvas<'_>, scales: &Scales, pitch: f32) {
    canvas.layer(LayerId::Attitude);
    let reach = PITCH_REACH / PITCH;
    let view = [(pitch - reach).max(-ZENITH), (pitch + reach).min(ZENITH)];
    let up = |value: f32| (pitch - value) * PITCH;
    let half = |value: f32, mark: Mark| match mark {
        Mark::Major if value % 10.0 == 0.0 => 80.0,
        Mark::Major => 40.0,
        _ => 20.5,
    };
    let style = Text::new(FaceId::FlightBold, PITCH_FIGURE, WHITE);
    // Whether a mark that goes `out` to each side, with its figures, stays within reach.
    let fits = |value: f32, out: f32| {
        let up = up(value).abs() + PITCH_FIGURE / 2.0;
        out.hypot(up) < PITCH_REACH
    };
    let with_figure = |canvas: &mut Canvas<'_>, value: f32| {
        let wide = canvas.width(style, &format!("{}", value.abs()));
        half(value, Mark::Major) + PITCH_GAP + wide
    };
    scales.ticks(Scale::Pitch, view, |value, mark| {
        let out = match mark {
            Mark::Major => with_figure(canvas, value),
            _ => half(value, mark),
        };
        // The horizon stands at zero.
        if value != 0.0 && fits(value, out) {
            let (half, y) = (half(value, mark), up(value));
            canvas.edged_line(pt(-half, y), pt(half, y), 2.7, WHITE);
        }
    });
    for marks in scales.of(Scale::Pitch, Mark::Label) {
        for value in marks
            .between(view[0], view[1])
            .filter(|value| *value != 0.0)
        {
            if !fits(value, with_figure(canvas, value)) {
                continue;
            }
            let figure = format!("{}", value.abs());
            let (out, y) = (half(value, Mark::Major) + PITCH_GAP, up(value));
            canvas.edged_text(pt(-out, y), style.right(), BLACK, &figure);
            canvas.edged_text(pt(out, y), style.left(), BLACK, &figure);
        }
    }
}

/// The arc with its ticks and the triangle at zero, which stand still. A tick is dim behind the words that go
/// down to `words`: 02537-03a#fig-2-63.
fn roll_scale(canvas: &mut Canvas<'_>, scales: &Scales, colour: Rgba8, words: f32) {
    canvas.layer(LayerId::Attitude);
    let end = scales.roll_end;
    let sweep = [-end.to_radians(), 2.0 * end.to_radians()];
    canvas.arc(NOSE, ROLL, sweep, LINE, colour);
    scales.ticks(Scale::Roll, [-end, end], |value, mark| {
        // The triangle stands there.
        if value != 0.0 {
            let long = if mark == Mark::Major { 42.0 } else { 22.0 };
            let at = |out: f32| polar(NOSE, ROLL + out, value.to_radians());
            let (arc, end) = (at(0.0), at(long));
            let is_behind = end.x < notices::WHOLE.right() && end.y < 0.0 * words;
            let clear = if is_behind {
                long * ((arc.y - words) / (arc.y - end.y)).max(0.0)
            } else {
                long
            };
            if clear > 0.0 {
                canvas.line(arc, at(clear), LINE, colour);
            }
            if is_behind {
                canvas.line(at(clear), end, LINE, BEHIND);
            }
        }
    });
    let top = NOSE.y - ROLL;
    triangle(canvas, pt(NOSE.x, top - 3.0), -29.0, colour);
}

/// The pointer under the arc. It turns with the horizon.
fn roll_pointer(canvas: &mut Canvas<'_>, colour: Rgba8) {
    triangle(canvas, pt(0.0, 4.0 - ROLL), 28.0, colour);
}

/// The bar under the pointer. It goes where a ball in a tube would: away from the force.
fn slip_bar(canvas: &mut Canvas<'_>, force: f32) {
    let aside = (-force * SLIP).clamp(-SLIP_END, SLIP_END);
    let [top, foot] = [167.0 - NOSE.y, 176.0 - NOSE.y];
    let corners = [(-17.0, top), (17.0, top), (23.0, foot), (-23.0, foot)];
    canvas.polygon(&corners.map(|(x, y)| pt(aside + x, y)), WHITE);
}

/// A triangle with its point at `tip` and its foot, 28 units wide, `down` below that.
fn triangle(canvas: &mut Canvas<'_>, tip: Point, down: f32, colour: Rgba8) {
    let foot = tip.y + down;
    let corners = [tip, pt(tip.x + 14.0, foot), pt(tip.x - 14.0, foot)];
    canvas.polygon(&corners, colour);
}

/// The symbol of the aircraft for the single cue: two wedges from the nose and a mark for each wing.
/// `look` is what becomes of its colours.
fn aircraft(canvas: &mut Canvas<'_>, look: impl Fn(Rgba8) -> Rgba8) {
    let [white, shaded_side, edge] = [WHITE, SHADED, BLACK].map(look);
    for side in [-1.0, 1.0] {
        let at = |x: f32, y: f32| pt(NOSE.x + side * x, y);
        let foot = 456.0;
        let wedge = |canvas: &mut Canvas<'_>, corners: [Point; 3], colour: Rgba8| {
            canvas.edged_polygon(&corners, colour, 2.0, edge);
        };
        wedge(canvas, [NOSE, at(185.0, foot), at(98.0, foot)], shaded_side);
        canvas.polygon(&[NOSE, at(183.0, foot - 1.0), at(138.0, foot - 1.0)], white);
        let [top, middle, bottom] = [404.0, NOSE.y, 417.0];
        let bar = [
            at(237.0, middle),
            at(242.0, top),
            at(307.0, top),
            at(307.0, bottom),
            at(242.0, bottom),
        ];
        canvas.edged_polygon(&bar, white, 2.0, edge);
        let shaded = [at(238.0, middle + 1.0), at(306.0, middle + 1.0)];
        let below = [at(306.0, bottom - 1.0), at(242.0, bottom - 1.0)];
        canvas.polygon(&[shaded[0], shaded[1], below[0], below[1]], shaded_side);
    }
}

#[cfg(test)]
mod tests;
