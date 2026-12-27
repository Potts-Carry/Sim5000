// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The button bar: 02537-03a#fig-a-2 and #fig-a-3. The places are from the first, which is as large as the
//! screen; the second is smaller and gives them to a few units only.
//!
//! In place of the shades of the original the symbols have one ground that becomes darker downwards, or one
//! colour.

use sim_glass::{Canvas, Point, Rect, Rgba8, pt};
use sim5000_avionics::controller::{Button, Controller, Page, Screen};

use super::keypad;
use super::tiles::write;
use crate::colours::{BLACK, SIGN, SIGN_LOW, WHITE};

/// The ground of a button at its upper edge and at its foot, and its edge.
const GROUND: [Rgba8; 2] = [Rgba8::rgb(76, 114, 140), Rgba8::rgb(40, 45, 46)];
const EDGE: Rgba8 = Rgba8::rgb(86, 108, 123);
/// The colour of the arrows, between the light and the dark of the original.
const ARROW: Rgba8 = Rgba8::rgb(107, 188, 209);
/// An arrow and a label that lead nowhere now, as at the ends of a list: 02537-03a#fig-4-24.
const DIM: Rgba8 = Rgba8::rgb(66, 92, 101);
pub(super) const SUBDUED: Rgba8 = Rgba8::rgb(93, 96, 98);
/// The upper edge and the height of every button.
const TOP: f32 = 536.8;
const HIGH: f32 = 65.4;
/// The middle of the labels, and the height of their letters.
const LABEL: f32 = 591.5;
const LETTERS: f32 = 11.5;
/// How far down the light of a button goes.
const LIGHT: f32 = 14.0;

/// The buttons that every page can have, from left to right, and where each of them is.
const LEFT: [(Button, [f32; 2]); 5] = [
    (Button::Back, [2.0, 68.5]),
    (Button::Home, [87.0, 153.5]),
    (Button::Message, [172.0, 238.5]),
    // One of the two is there at a time: 02537-03a#fig-1-17 and #fig-1-18.
    (Button::Full, [257.0, 323.5]),
    (Button::Half, [257.0, 323.5]),
];
/// Those of a list, and that of an entry: 02537-03a#fig-4-61.
const OF_LIST: [(Button, [f32; 2]); 2] =
    [(Button::Up, [346.0, 412.5]), (Button::Down, [412.5, 479.0])];
const OF_ENTRY: [(Button, [f32; 2]); 1] = [(Button::Enter, [372.0, 477.0])];

/// Where each button that `page` can have is.
pub(super) fn places(page: Page) -> impl Iterator<Item = (Button, Rect)> {
    let right: &[(Button, [f32; 2])] = match page {
        Page::Messages { .. } => &OF_LIST,
        Page::Code { .. }
        | Page::Time { .. }
        | Page::Minimums { .. }
        | Page::Speed { .. }
        | Page::Of(Screen::Minimums) => &OF_ENTRY,
        Page::Of(_) | Page::Transponder { .. } | Page::Source { .. } | Page::Orientation => &[],
    };
    let place = |[left, right]: [f32; 2]| Rect::new(left, TOP, right - left, HIGH);
    let all = LEFT.into_iter().chain(right.iter().copied());
    all.map(move |(button, ends)| (button, place(ends)))
}

/// Draws the buttons that are there now. One that does nothing now is subdued.
pub(super) fn draw(canvas: &mut Canvas<'_>, controller: &Controller) {
    for (button, place) in places(controller.page) {
        if !controller.shows(button) {
            continue;
        }
        let (letters, colour) = if controller.has(button) {
            (WHITE, ARROW)
        } else {
            (SUBDUED, DIM)
        };
        canvas.fill(place, GROUND[1]);
        let light = Rect::new(place.x, place.y, place.w, LIGHT);
        canvas.shade(light, GROUND[0], GROUND[1]);
        canvas.frame(place, 1.5, EDGE);
        let label = match button {
            Button::Back => {
                // Assumed: it says 'Cancel' as soon as there is something to give up.
                if controller.page.has_entry() {
                    back(canvas, DIM);
                    cross(canvas);
                    "Cancel"
                } else {
                    back(canvas, ARROW);
                    "Back"
                }
            }
            Button::Home => {
                house(canvas, place.centre().x);
                "Home"
            }
            Button::Full => {
                corners(canvas, place, true);
                "Full"
            }
            Button::Half => {
                corners(canvas, place, false);
                "Half"
            }
            Button::Up => {
                arrow(canvas, place, [581.5, 544.0], colour);
                "Up"
            }
            Button::Down => {
                arrow(canvas, place, [544.0, 581.5], colour);
                "Down"
            }
            Button::Enter => {
                enter(canvas, colour);
                let at = pt(place.centre().x, 566.0);
                write(canvas, at, (LETTERS, letters), place.w - 10.0, "Enter");
                continue;
            }
            _ => {
                message(canvas);
                "MSG"
            }
        };
        let middle = pt(place.centre().x, LABEL);
        write(canvas, middle, (LETTERS, letters), place.w - 10.0, label);
    }
}

/// An arrow that turns back to the left.
fn back(canvas: &mut Canvas<'_>, colour: Rgba8) {
    let head = [pt(8.6, 563.2), pt(26.1, 548.5), pt(28.1, 570.0)];
    canvas.polygon(&head, colour);
    let body: [Point; 9] = [
        pt(26.1, 553.5),
        pt(41.6, 551.5),
        pt(53.6, 556.5),
        pt(59.1, 566.0),
        pt(57.1, 573.5),
        pt(52.1, 578.5),
        pt(48.6, 568.0),
        pt(40.6, 562.0),
        pt(27.1, 563.0),
    ];
    canvas.polygon(&body, colour);
    let end = [
        pt(48.6, 568.0),
        pt(52.1, 578.5),
        pt(29.6, 581.5),
        pt(30.6, 572.0),
    ];
    canvas.polygon(&end, colour);
}

/// The cross over that arrow while it gives an entry up: 02537-03a#fig-4-122.
fn cross(canvas: &mut Canvas<'_>) {
    for [from, to] in [[561.0, 580.0], [580.0, 561.0]] {
        canvas.line(pt(27.0, from), pt(44.0, to), 3.5, ARROW);
    }
}

/// The arrow below 'Enter', which comes down from the right and leads to the left.
fn enter(canvas: &mut Canvas<'_>, colour: Rgba8) {
    canvas.line(pt(459.0, 573.0), pt(459.0, 585.0), 3.0, colour);
    keypad::arrow(canvas, [391.0, 460.5], 585.0, colour);
}

/// A house with its middle at `x`: 02537-03a#fig-4-24.
fn house(canvas: &mut Canvas<'_>, x: f32) {
    let roof = [pt(x, 546.0), pt(x + 31.0, 567.5), pt(x - 31.0, 567.5)];
    canvas.polygon(&roof, ARROW);
    canvas.fill(Rect::new(x - 22.0, 567.0, 44.0, 14.5), ARROW);
    canvas.fill(Rect::new(x - 4.0, 565.0, 8.0, 16.5), GROUND[1]);
}

/// Four arrows, from the middle to the corners when they lead `outwards`, or from there to the middle.
fn corners(canvas: &mut Canvas<'_>, place: Rect, outwards: bool) {
    /// The height of the middle, how far from there the arrows are, and how long their edges are.
    const MIDDLE: f32 = 560.5;
    const FAR: f32 = 17.5;
    const NEAR: f32 = 5.0;
    const HEAD: f32 = 9.0;
    let (tip, back, edge) = if outwards {
        (FAR, NEAR, FAR - HEAD)
    } else {
        (NEAR, FAR, NEAR + HEAD)
    };
    let neck = (tip + edge) / 2.0;
    for right in [-1.0, 1.0] {
        for down in [-1.0, 1.0] {
            let at = |x: f32, y: f32| pt(place.centre().x + right * x, MIDDLE + down * y);
            canvas.polygon(&[at(tip, tip), at(edge, tip), at(tip, edge)], ARROW);
            canvas.line(at(neck, neck), at(back, back), 4.5, ARROW);
        }
    }
}

/// The letter in its field, as in the sign on the flight displays.
fn message(canvas: &mut Canvas<'_>) {
    const FIELD: Rect = Rect::new(186.0, 544.0, 38.7, 38.0);
    canvas.shade(FIELD, SIGN, SIGN_LOW);
    let [left, right] = [FIELD.x + 7.5, FIELD.right() - 7.5];
    let (top, foot) = (FIELD.y + 5.0, FIELD.bottom() - 3.0);
    let letter = [
        pt(left, foot),
        pt(left, top),
        pt(FIELD.centre().x, FIELD.y + 20.5),
        pt(right, top),
        pt(right, foot),
    ];
    canvas.path(&letter, 5.0, BLACK);
}

/// An arrow head from the height `back` to the height of its `tip`.
fn arrow(canvas: &mut Canvas<'_>, place: Rect, [back, tip]: [f32; 2], colour: Rgba8) {
    let x = place.centre().x;
    let notch = back + (tip - back) * 0.19;
    let half = [pt(x, tip), pt(x + 16.0, back), pt(x, notch)];
    canvas.polygon(&half, colour);
    let other = [pt(x, tip), pt(x, notch), pt(x - 16.0, back)];
    canvas.polygon(&other, colour);
}
