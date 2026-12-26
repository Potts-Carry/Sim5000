// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The compass with the heading at its top, the track over the ground and the selected heading on it, and
//! the rate of turn above it.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-2-31, #fig-2-30, #fig-2-27, #fig-2-24 and
//! #fig-2-1, to about a unit. What is assumed says so.

use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Rgba8, Text, polar, pt};
use sim5000_avionics::flight::Flight;
use sim5000_avionics::scales::{Mark, Scale};

use super::missing::{Missing, named};
use super::{Scales, TURN, angle};
use crate::colours::{BLACK, BOX, CARD, CYAN, MAGENTA, WHITE};

/// All of it, with the boxes of the heading and of the selected one.
pub(super) const WHOLE: Rect = Rect::new(682.0, 583.0, 524.8, 525.5);
/// The middle of the compass.
const CENTRE: Point = pt(960.8, 862.5);
/// Radius of the card.
const RADIUS: f32 = 215.0;
/// Radius on which the letters and figures stand.
const LETTERS: f32 = 178.0;
/// The box with the heading.
const HEADING: Rect = Rect::new(897.5, 583.0, 126.0, 51.0);
/// The box with the selected heading: 02537-03a#fig-2-31, and its place also in #fig-2-1.
const SELECTED: Rect = Rect::new(682.0, 625.0, 140.0, 41.0);
/// The left end of its letters and the right end of its figures.
const SELECTED_LETTERS: [f32; 2] = [687.0, 818.0];
/// Radius of the middle of the bug.
const BUG: f32 = 202.0;
/// Degrees to each side over which the scale of the turn goes.
const TURN_END: f32 = 25.0;
/// Radius to which the ground of that scale goes.
const TURN_TOP: f32 = 246.0;
/// Radius and width of the arc of the turn.
const TREND: f32 = 222.0;
const TREND_WIDTH: f32 = 7.5;
/// Seconds that the arc looks ahead: 02537-03a#s2-1-turn-rate-indicator.
const AHEAD: f32 = 6.0;
/// The rate in degrees a second above which the arc stays and ends in an arrowhead, from the same place.
const FASTEST: f32 = 4.0;
/// Degrees that the arrowhead goes on beyond the end of the arc.
const HEAD: f32 = 5.5;

/// The plate that says that the heading is missing, and its letters: 02537-03a#fig-2-27.
const NO_HEADING: Rect = Rect::new(1035.5, 583.0, 68.5, 28.0);
const NO_HEADING_LETTERS: f32 = 21.7;
/// The box that says that the compass turns by the track.
const BY_TRACK: Rect = Rect::new(841.5, 581.0, 53.5, 39.0);
/// The part of the box of the heading that is crossed out: 02537-03a#fig-2-29.
const CROSSED: Rect = Rect::new(907.5, 584.0, 106.0, 49.0);

/// Draws the compass. It turns by the heading, without one by the track, and without both it stands still.
pub(super) fn draw(canvas: &mut Canvas<'_>, scales: &Scales, flight: &Flight) {
    let heading = angle(flight.heading_deg, TURN);
    let track = angle(flight.track_deg, TURN);
    canvas.layer(LayerId::Tapes);
    canvas.disc(CENTRE, RADIUS, CARD);
    scales.ticks(Scale::CompassEdge, [-180.0, 180.0], |angle, _| {
        // The lubber line stands there.
        if angle != 0.0 {
            tick(canvas, angle, [220.0, 242.0], 3.4);
        }
    });
    let top = heading.or(track);
    card(canvas, scales, top.unwrap_or_default());
    // Without a rate its ticks alone would say that there is no turn.
    let rate = heading.and(flight.turn_rate_deg_s.valid());
    // From below: the scale of the turn, the bug, the track, the triangle under the box. Assumed: that the
    // track lies over the bug.
    if rate.is_some() {
        turn_scale(canvas, scales);
    }
    if let Some(top) = top {
        letters(canvas, scales, top);
        if let Some(selected) = flight.selected_heading_deg {
            bug(canvas, f32::from(selected) - top);
        }
        if let Some(track) = track {
            diamond(canvas, track - top);
        }
    }
    aircraft(canvas);
    if let Some(selected) = flight.selected_heading_deg {
        selected_heading(canvas, selected);
    }
    match (heading, track) {
        (Some(heading), _) => {
            canvas.layer(LayerId::Guidance);
            if let Some(rate) = rate {
                trend(canvas, rate as f32);
            }
            lubber_line(canvas);
            number(canvas, heading, WHITE);
        }
        (None, Some(track)) => {
            number(canvas, track, MAGENTA);
            canvas.fill(BY_TRACK, BOX);
            let style = Text::new(FaceId::Flight, 17.6, MAGENTA);
            canvas.text(BY_TRACK.centre(), style, "TRK");
            named(canvas, NO_HEADING, NO_HEADING_LETTERS, "HDG");
        }
        (None, None) => {
            canvas.layer(LayerId::Guidance);
            frame(canvas);
            Missing::Red.field(canvas, CROSSED);
            Missing::Red.cross(canvas, CROSSED);
            named(canvas, NO_HEADING, NO_HEADING_LETTERS, "HDG");
        }
    }
}

/// The box above the compass with `degrees` in it.
fn number(canvas: &mut Canvas<'_>, degrees: f32, colour: Rgba8) {
    canvas.layer(LayerId::Guidance);
    frame(canvas);
    let style = Text::new(FaceId::Flight, 34.0, colour);
    let words = format!("{:03}°", whole_degrees(degrees));
    canvas.text(HEADING.centre(), style, &words);
}

/// The box above the compass, empty.
fn frame(canvas: &mut Canvas<'_>) {
    canvas.rounded(HEADING, 3.0, Some(BLACK), Some((1.0, WHITE)));
}

/// The heading as it is read out: from 1 to 360, since north is 360.
fn whole_degrees(heading: f32) -> u16 {
    match heading.round().rem_euclid(360.0) as u16 {
        0 => 360,
        degrees => degrees,
    }
}

/// A white line outwards at `angle` degrees from the top.
fn tick(canvas: &mut Canvas<'_>, angle: f32, [from, to]: [f32; 2], width: f32) {
    let at = |radius: f32| polar(CENTRE, radius, angle.to_radians());
    canvas.line(at(from), at(to), width, WHITE);
}

/// One turn, without its end, which is its beginning.
const ROUND: [f32; 2] = [0.0, 359.0];

/// The ticks that turn with the heading.
fn card(canvas: &mut Canvas<'_>, scales: &Scales, heading: f32) {
    scales.ticks(Scale::Compass, ROUND, |value, mark| {
        let (from, width) = if mark == Mark::Major {
            (194.0, 2.4)
        } else {
            (204.0, 2.9)
        };
        tick(canvas, value - heading, [from, RADIUS], width);
    });
}

/// The letters and figures that turn with it.
fn letters(canvas: &mut Canvas<'_>, scales: &Scales, heading: f32) {
    let style = Text::new(FaceId::FlightBold, 22.0, WHITE);
    for marks in scales.of(Scale::Compass, Mark::Label) {
        for value in marks.between(ROUND[0], ROUND[1]) {
            let angle = (value - heading).to_radians();
            canvas.placed(polar(CENTRE, LETTERS, angle), angle, |canvas| {
                canvas.edged_text(pt(0.0, 0.0), style, BLACK, &name(value));
            });
        }
    }
}

/// How the compass names a heading.
fn name(heading: f32) -> String {
    match heading as u16 {
        0 => "N".to_owned(),
        90 => "E".to_owned(),
        180 => "S".to_owned(),
        270 => "W".to_owned(),
        degrees => (degrees / 10).to_string(),
    }
}

/// The track, `angle` degrees from the top: 02537-03a#fig-2-27. In #fig-2-28 the lubber line lies over it.
fn diamond(canvas: &mut Canvas<'_>, angle: f32) {
    let angle = angle.to_radians();
    canvas.placed(polar(CENTRE, 212.5, angle), angle, |canvas| {
        let corners = [pt(0.0, -15.5), pt(7.2, 0.0), pt(0.0, 15.5), pt(-7.2, 0.0)];
        canvas.edged_polygon(&corners, MAGENTA, 1.0, BLACK);
    });
}

/// The bug of the selected heading, `angle` degrees from the top, with a notch into which the triangle under
/// the box of the heading fits: 02537-03a#fig-2-31. The notch is measured there and in #fig-2-14, whose bug
/// has the same shape.
fn bug(canvas: &mut Canvas<'_>, angle: f32) {
    let angle = angle.to_radians();
    canvas.placed(polar(CENTRE, BUG, angle), angle, |canvas| {
        let corners = [
            pt(-18.8, -8.7),
            pt(-6.3, -8.7),
            pt(0.0, 3.3),
            pt(6.3, -8.7),
            pt(18.8, -8.7),
            pt(18.8, 8.8),
            pt(-18.8, 8.8),
        ];
        canvas.edged_polygon(&corners, CYAN, 1.0, BLACK);
    });
}

/// The box with the selected heading. It stays when the present one is missing: the crew has chosen it.
fn selected_heading(canvas: &mut Canvas<'_>, degrees: u16) {
    canvas.layer(LayerId::Guidance);
    canvas.rounded(SELECTED, 4.0, Some(BOX), None);
    let [left, right] = SELECTED_LETTERS;
    let name = Text::new(FaceId::Flight, 17.6, WHITE).left();
    canvas.text(pt(left, 647.5), name, "HDG");
    let figures = Text::new(FaceId::Flight, 22.0, CYAN).right();
    canvas.text(pt(right, 646.2), figures, &format!("{degrees:03}°"));
}

/// The part of a ring round the compass between two angles in degrees from the top, with straight ends: the
/// ends of an arc are round.
fn band(canvas: &mut Canvas<'_>, [from, to]: [f32; 2], [inner, outer]: [f32; 2], colour: Rgba8) {
    const STEPS: u8 = 24;
    let at = |radius: f32, step: u8| {
        let angle = from + (to - from) * f32::from(step) / f32::from(STEPS);
        polar(CENTRE, radius, angle.to_radians())
    };
    let above = (0..=STEPS).map(|step| at(outer, step));
    let below = (0..=STEPS).rev().map(|step| at(inner, step));
    let corners: Vec<Point> = above.chain(below).collect();
    canvas.polygon(&corners, colour);
}

/// The ground above the card with the marks for half the standard rate and for the standard rate.
fn turn_scale(canvas: &mut Canvas<'_>, scales: &Scales) {
    band(canvas, [-TURN_END, TURN_END], [RADIUS, TURN_TOP], CARD);
    scales.ticks(Scale::Turn, [-TURN_END, TURN_END], |angle, _| {
        // The lubber line stands at zero. The mark for the standard rate is the longer one.
        if angle != 0.0 {
            let long = if angle.abs() > 9.0 { 24.0 } else { 17.0 };
            tick(canvas, angle, [219.0, 219.0 + long], 3.4);
        }
    });
}

/// The arc from the lubber line to the heading in six seconds.
fn trend(canvas: &mut Canvas<'_>, rate: f32) {
    let end = rate.clamp(-FASTEST, FASTEST) * AHEAD;
    if end == 0.0 {
        return;
    }
    let sweep = [end.min(0.0).to_radians(), end.abs().to_radians()];
    canvas.arc(CENTRE, TREND, sweep, TREND_WIDTH, MAGENTA);
    if rate.abs() > FASTEST {
        let at = |out: f32, angle: f32| polar(CENTRE, TREND + out, angle.to_radians());
        let tip = at(0.0, end + HEAD.copysign(end));
        canvas.polygon(&[tip, at(10.0, end), at(-10.0, end)], MAGENTA);
    }
}

/// The symbol of the aircraft in the middle, which stands still: measured in 02537-03a#fig-2-31. The line
/// across its nose is left out.
fn aircraft(canvas: &mut Canvas<'_>) {
    canvas.layer(LayerId::Guidance);
    let body = [(0.9, -25.8), (2.9, -17.6), (2.9, 16.0), (1.6, 23.0)];
    let wings = [(2.9, -3.3), (30.7, 0.2), (30.7, 3.7), (2.9, 6.9)];
    let engines = [(7.1, 3.0), (7.1, 16.0)];
    let tail = [(1.6, 22.6), (11.1, 23.2), (11.1, 26.6)];
    for half in [&body[..], &wings, &engines, &tail] {
        // The right half from the front to the back, and the left one back again.
        let right = half.iter().map(|(x, y)| (*x, *y));
        let left = half.iter().rev().map(|(x, y)| (-x, *y));
        let corners = right
            .chain(left)
            .map(|(x, y)| pt(CENTRE.x + x, CENTRE.y + y));
        canvas.polygon(&corners.collect::<Vec<Point>>(), WHITE);
    }
}

/// The triangle under the box of the heading.
fn lubber_line(canvas: &mut Canvas<'_>) {
    let foot = HEADING.bottom();
    let corners = [
        pt(CENTRE.x, CENTRE.y - 200.0),
        pt(CENTRE.x + 11.0, foot),
        pt(CENTRE.x - 11.0, foot),
    ];
    canvas.polygon(&corners, WHITE);
}

#[cfg(test)]
mod tests;
