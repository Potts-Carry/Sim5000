// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pane 'Navigation Map' as the one large pane of the multi-function display: the aircraft, its range ring
//! and which way is up, on a plain ground.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-1-22 and #fig-5-8, to a few units. What is assumed
//! says so.

use sim_glass::{Align, Canvas, FaceId, LayerId, Point, Rect, Text, polar, pt};
use sim5000_avionics::map::{Map, Orientation, Position, Range};

use crate::colours::{AMBER, BLACK, CYAN, GREY, WHITE};
use crate::symbol::aircraft;

/// All of it, with the border. The strip above it belongs to the fields with navigation data.
const WHOLE: Rect = Rect::new(424.0, 47.0, 1496.0, 1153.0);
/// How wide the border is.
const BORDER: f32 = 4.0;
/// The bar with the title.
const TITLE: Rect = Rect::new(424.0, 47.0, 1496.0, 27.0);
/// The left end and the middle of the letters that say which way is up, and their height.
const UP: Point = pt(434.0, 87.0);
const UP_LETTERS: f32 = 15.0;
/// The middle of the arrow to north.
const NORTH: Point = pt(466.0, 137.0);
/// The width of the ring and of its ticks.
const LINE: f32 = 2.0;
/// Degrees to each side of the top over which the arc goes.
const END: f32 = 58.0;

/// Where the aircraft and its ring are.
struct Place {
    at: Point,
    radius: f32,
    /// Where the range stands on the ring, in degrees from the top.
    range: f32,
}

/// With north at the top the aircraft is in the middle of the map.
const MIDDLE: Place = Place {
    at: pt(1172.0, 637.0),
    radius: 281.0,
    range: -45.0,
};
/// Otherwise it is lower, and more of what is ahead is seen.
const LOWER: Place = Place {
    at: pt(1172.0, 852.0),
    radius: 390.0,
    range: -42.0,
};

/// Draws the pane. Its border and its title are cyan, as the left controller has them.
pub(crate) fn draw(canvas: &mut Canvas<'_>, map: &Map) {
    canvas.layer(LayerId::Tapes);
    canvas.frame(WHOLE.inset(BORDER / 2.0), BORDER, CYAN);
    canvas.fill(TITLE, CYAN);
    let style = Text::new(FaceId::Bold, 13.0, BLACK);
    canvas.text(TITLE.centre(), style, "Navigation Map");
    let top = map.top();
    // Without a position there is no place for the aircraft, and nothing around it. Assumed: that the rest
    // stays, and where the words stand.
    if map.position() == Position::Unknown {
        canvas.layer(LayerId::Annunciation);
        let style = Text::new(FaceId::FlightBold, 22.0, AMBER);
        canvas.edged_text(MIDDLE.at, style, BLACK, "NO FMS POSITION");
    } else {
        let place = match map.at_top() {
            Some(degrees) => {
                arc(canvas, degrees as f32, top);
                LOWER
            }
            None => {
                canvas.ring(MIDDLE.at, MIDDLE.radius, LINE, WHITE);
                MIDDLE
            }
        };
        canvas.layer(LayerId::Guidance);
        range(canvas, &place, map.range);
        symbol(canvas, place.at, map);
    }
    canvas.layer(LayerId::Guidance);
    up(canvas, top);
    if let Some(north) = map.north() {
        arrow(canvas, (north as f32).to_radians());
    }
}

/// The words that say which way is up.
fn up(canvas: &mut Canvas<'_>, top: Orientation) {
    let words = match top {
        Orientation::Heading => "HDG UP",
        Orientation::Track => "TRK UP",
        Orientation::North => "NORTH UP",
    };
    let style = Text::new(FaceId::Flight, UP_LETTERS, WHITE).left();
    canvas.text(UP, style, words);
}

/// The arrow to north. Its letter stays upright.
fn arrow(canvas: &mut Canvas<'_>, clockwise_rad: f32) {
    canvas.placed(NORTH, clockwise_rad, |canvas| {
        let corners = [
            pt(0.0, -30.0),
            pt(20.5, 30.0),
            pt(0.0, 19.0),
            pt(-20.5, 30.0),
        ];
        canvas.polygon(&corners, WHITE);
    });
    canvas.text(NORTH, Text::new(FaceId::FlightBold, 13.0, BLACK), "N");
}

/// The part of the ring that is ahead, as a compass with `top` degrees at its top.
fn arc(canvas: &mut Canvas<'_>, top: f32, up: Orientation) {
    let Place { at, radius, .. } = LOWER;
    let sweep = [-END, 2.0 * END].map(f32::to_radians);
    canvas.arc(at, radius, sweep, LINE, WHITE);
    let place = |out: f32, angle: f32| polar(at, radius + out, angle.to_radians());
    let mut tick = |angle: f32, [from, to]: [f32; 2]| {
        canvas.line(place(from, angle), place(to, angle), LINE, WHITE);
    };
    tick(-END, [0.0, 10.0]);
    tick(END, [0.0, 10.0]);
    for step in 0..36_u16 {
        let degrees = f32::from(step) * 10.0;
        let angle = (degrees - top + 180.0).rem_euclid(360.0) - 180.0;
        if angle.abs() <= END {
            tick(angle, [-8.5, 0.0]);
        }
    }
    if up == Orientation::Track {
        tick(0.0, [0.0, 10.0]);
    }
    let figures = Text::new(FaceId::Flight, 15.0, WHITE);
    for step in 1..=12_u16 {
        let degrees = step * 30;
        let angle = (f32::from(degrees) - top + 180.0).rem_euclid(360.0) - 180.0;
        if angle.abs() <= END {
            canvas.text(place(-24.0, angle), figures, &format!("{degrees:03}"));
        }
    }
    if up == Orientation::Heading {
        let corners = [(0.0, 8.5), (12.5, -15.5), (-12.5, -15.5)];
        let corners = corners.map(|(x, y)| pt(at.x + x, at.y - radius + y));
        canvas.polygon(&corners, WHITE);
    }
}

/// The range in its box on the ring.
fn range(canvas: &mut Canvas<'_>, place: &Place, range: Range) {
    let (figures, letters) = match range {
        Range::Feet(feet) => (feet.to_string(), "FT"),
        Range::Miles(miles) => (miles.to_string(), "NM"),
    };
    let style = Text::new(FaceId::Flight, 16.0, CYAN);
    let unit = style.sized(11.0);
    let wide = canvas.width(style, &figures) + canvas.width(unit, letters);
    let at = polar(place.at, place.radius, place.range.to_radians());
    let field = Rect::new(at.x - wide / 2.0 - 9.0, at.y - 16.5, wide + 18.0, 33.0);
    canvas.rounded(field, 4.0, Some(BLACK), Some((LINE, WHITE)));
    canvas.runs(at, Align::Centre, &[(style, &figures), (unit, letters)]);
}

/// The aircraft, or what stands for it without a heading: 02537-03a#tab-5-5. How large that is is assumed, and
/// that it is the same aircraft as on the compass.
fn symbol(canvas: &mut Canvas<'_>, at: Point, map: &Map) {
    if let Some(nose) = map.nose() {
        aircraft(canvas, at, (nose as f32).to_radians());
    } else {
        canvas.disc(at, 17.0, BLACK);
        canvas.disc(at, 15.0, GREY);
        canvas.ring(at, 9.0, LINE, WHITE);
        canvas.disc(at, 3.0, BLACK);
    }
    if map.position() == Position::Reckoned {
        canvas.layer(LayerId::Annunciation);
        canvas.edged_text(at, Text::new(FaceId::FlightBold, 17.0, AMBER), BLACK, "DR");
    }
}

#[cfg(test)]
mod tests;
