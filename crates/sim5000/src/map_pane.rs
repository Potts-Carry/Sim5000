// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pane 'Navigation Map' of the multi-function display, as the one large pane or as one of two halves: the
//! aircraft, its range ring and which way is up, on a plain ground.
//!
//! Places and sizes are derived: measured in 02537-03a#fig-1-22 and #fig-5-8, and those of a half in #fig-1-16 and
//! #fig-1-17, to a few units. What is assumed says so.

use sim_glass::{Align, Canvas, FaceId, LayerId, Point, Rect, Text, polar, pt};
use sim5000_avionics::crew::Side;
use sim5000_avionics::map::{Map, Orientation, Position, Range};
use sim5000_avionics::panes::Panes;
use sim5000_avionics::screens::HEIGHT;

use crate::colours::{AMBER, BLACK, CYAN, GREY, PURPLE, WHITE};
use crate::symbol::aircraft;

/// The upper edge. The strip above it belongs to the fields with navigation data.
const TOP: f32 = 47.0;
/// How wide the border is.
const BORDER: f32 = 4.0;
/// How high the bar with the title is.
const TITLE: f32 = 27.0;
/// The left end and the middle of the letters that say which way is up, from the left edge, and their height.
const UP: Point = pt(10.0, 87.0);
const UP_LETTERS: f32 = 15.0;
/// The middle of the arrow to north, from the left edge.
const NORTH: Point = pt(42.0, 137.0);
/// The width of the ring and of its ticks.
const LINE: f32 = 2.0;

/// Where the aircraft and its ring are.
struct Place {
    at: Point,
    radius: f32,
    /// Where the range stands on the ring, in degrees from the top.
    range: f32,
}

/// Where a pane is, and where the aircraft is in it while something else than north is up.
#[derive(Clone, Copy)]
struct Room {
    left: f32,
    wide: f32,
    /// The height and the radius of the arc, how many degrees it goes to each side of the top, and where the
    /// range stands on it.
    height: f32,
    radius: f32,
    end: f32,
    range: f32,
}

/// All that the engine indications leave.
const LARGE: Room = Room {
    left: 424.0,
    wide: 1496.0,
    height: 852.0,
    radius: 390.0,
    end: 58.0,
    range: -42.0,
};
/// The left and the right half of that.
const HALVES: [Room; 2] = [half(424.0), half(1172.0)];

const fn half(left: f32) -> Room {
    Room {
        left,
        wide: 748.0,
        height: 821.5,
        radius: 370.0,
        end: 60.0,
        range: -45.0,
    }
}

impl Room {
    /// All of it, with the border.
    fn whole(&self) -> Rect {
        Rect::new(self.left, TOP, self.wide, HEIGHT as f32 - TOP)
    }

    fn title(&self) -> Rect {
        Rect::new(self.left, TOP, self.wide, TITLE)
    }

    /// With north at the top the aircraft is in the middle of the map.
    fn middle(&self) -> Place {
        Place {
            at: pt(self.whole().centre().x, 637.0),
            radius: 281.0,
            range: -45.0,
        }
    }

    /// Otherwise it is lower, and more of what is ahead is seen.
    fn lower(&self) -> Place {
        Place {
            at: pt(self.whole().centre().x, self.height),
            radius: self.radius,
            range: self.range,
        }
    }
}

/// Draws the one large pane, or both halves.
pub(crate) fn draw(canvas: &mut Canvas<'_>, panes: &Panes) {
    for side in Side::ALL {
        let room = match panes.full {
            Some(_) => LARGE,
            None => side.of(HALVES),
        };
        if let Some(map) = panes.map(side) {
            pane(canvas, &room, side, map);
        }
    }
}

/// Draws the pane that the controller of `side` works on. Border and title have the colour of that side.
fn pane(canvas: &mut Canvas<'_>, room: &Room, side: Side, map: &Map) {
    // That the letters on the dark bar are white is assumed: the figure is too small to tell.
    let (colour, letters) = side.of([(CYAN, BLACK), (PURPLE, WHITE)]);
    canvas.layer(LayerId::Tapes);
    canvas.frame(room.whole().inset(BORDER / 2.0), BORDER, colour);
    canvas.fill(room.title(), colour);
    let style = Text::new(FaceId::Bold, 13.0, letters);
    canvas.text(room.title().centre(), style, "Navigation Map");
    let top = map.top();
    // Without a position there is no place for the aircraft, and nothing around it. Assumed: that the rest
    // stays, and where the words stand.
    if map.position() == Position::Unknown {
        canvas.layer(LayerId::Annunciation);
        let style = Text::new(FaceId::FlightBold, 22.0, AMBER);
        canvas.edged_text(room.middle().at, style, BLACK, "NO FMS POSITION");
    } else {
        let place = match map.at_top() {
            Some(degrees) => {
                arc(canvas, room, degrees as f32, top);
                room.lower()
            }
            None => {
                let middle = room.middle();
                canvas.ring(middle.at, middle.radius, LINE, WHITE);
                middle
            }
        };
        canvas.layer(LayerId::Guidance);
        range(canvas, &place, map.range);
        symbol(canvas, place.at, map);
    }
    canvas.layer(LayerId::Guidance);
    up(canvas, pt(room.left + UP.x, UP.y), top);
    if let Some(north) = map.north() {
        let at = pt(room.left + NORTH.x, NORTH.y);
        arrow(canvas, at, (north as f32).to_radians());
    }
}

/// The words that say which way is up.
fn up(canvas: &mut Canvas<'_>, at: Point, top: Orientation) {
    let words = match top {
        Orientation::Heading => "HDG UP",
        Orientation::Track => "TRK UP",
        Orientation::North => "NORTH UP",
    };
    let style = Text::new(FaceId::Flight, UP_LETTERS, WHITE).left();
    canvas.text(at, style, words);
}

/// The arrow to north. Its letter stays upright.
fn arrow(canvas: &mut Canvas<'_>, at: Point, clockwise_rad: f32) {
    canvas.placed(at, clockwise_rad, |canvas| {
        let corners = [
            pt(0.0, -30.0),
            pt(20.5, 30.0),
            pt(0.0, 19.0),
            pt(-20.5, 30.0),
        ];
        canvas.polygon(&corners, WHITE);
    });
    canvas.text(at, Text::new(FaceId::FlightBold, 13.0, BLACK), "N");
}

/// The part of the ring that is ahead, as a compass with `top` degrees at its top.
fn arc(canvas: &mut Canvas<'_>, room: &Room, top: f32, up: Orientation) {
    let Place { at, radius, .. } = room.lower();
    let end = room.end;
    let sweep = [-end, 2.0 * end].map(f32::to_radians);
    canvas.arc(at, radius, sweep, LINE, WHITE);
    let place = |out: f32, angle: f32| polar(at, radius + out, angle.to_radians());
    let mut tick = |angle: f32, [from, to]: [f32; 2]| {
        canvas.line(place(from, angle), place(to, angle), LINE, WHITE);
    };
    tick(-end, [0.0, 10.0]);
    tick(end, [0.0, 10.0]);
    for step in 0..36_u16 {
        let degrees = f32::from(step) * 10.0;
        let angle = (degrees - top + 180.0).rem_euclid(360.0) - 180.0;
        if angle.abs() <= end {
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
        if angle.abs() <= end {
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
