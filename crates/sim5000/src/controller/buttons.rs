// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The button bar: 02537-03a#fig-a-2 and #fig-a-3. The places are from the first, which is as large as the
//! screen; the second is smaller and gives them to a few units only.
//!
//! In place of the shades of the original the symbols have one ground that becomes darker downwards, or one
//! colour.

use sim_glass::{Canvas, Point, Rect, Rgba8, pt};
use sim5000_avionics::controller::{Button, Controller};

use super::words;
use crate::colours::{BLACK, SIGN, SIGN_LOW};

/// The ground of a button at its upper edge and at its foot, and its edge.
const GROUND: [Rgba8; 2] = [Rgba8::rgb(76, 114, 140), Rgba8::rgb(40, 45, 46)];
const EDGE: Rgba8 = Rgba8::rgb(86, 108, 123);
/// The colour of the arrows, between the light and the dark of the original.
const ARROW: Rgba8 = Rgba8::rgb(107, 188, 209);
/// The upper edge and the height of every button.
const TOP: f32 = 536.8;
const HIGH: f32 = 65.4;
/// The middle of the labels, and the height of their letters.
const LABEL: f32 = 591.5;
const LETTERS: f32 = 11.5;
/// How far down the light of a button goes.
const LIGHT: f32 = 14.0;

/// Where a button is.
pub(super) const fn place(button: Button) -> Rect {
    let (left, right) = match button {
        Button::Back => (2.0, 68.5),
        Button::Message => (172.0, 238.5),
        Button::Up => (346.0, 412.5),
        Button::Down => (412.5, 479.0),
    };
    Rect::new(left, TOP, right - left, HIGH)
}

/// Draws the buttons that are there now.
pub(super) fn draw(canvas: &mut Canvas<'_>, controller: &Controller) {
    for button in controller.buttons() {
        let place = place(button);
        canvas.fill(place, GROUND[1]);
        let light = Rect::new(place.x, place.y, place.w, LIGHT);
        canvas.shade(light, GROUND[0], GROUND[1]);
        canvas.frame(place, 1.5, EDGE);
        match button {
            Button::Back => back(canvas),
            Button::Message => message(canvas),
            Button::Up => arrow(canvas, place, [581.5, 544.0]),
            Button::Down => arrow(canvas, place, [544.0, 581.5]),
        }
        let middle = pt(place.centre().x, LABEL);
        canvas.text_within(middle, words(LETTERS), place.w - 10.0, button.label());
    }
}

/// An arrow that turns back to the left.
fn back(canvas: &mut Canvas<'_>) {
    let head = [pt(8.6, 563.2), pt(26.1, 548.5), pt(28.1, 570.0)];
    canvas.polygon(&head, ARROW);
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
    canvas.polygon(&body, ARROW);
    let end = [
        pt(48.6, 568.0),
        pt(52.1, 578.5),
        pt(29.6, 581.5),
        pt(30.6, 572.0),
    ];
    canvas.polygon(&end, ARROW);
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
fn arrow(canvas: &mut Canvas<'_>, place: Rect, [back, tip]: [f32; 2]) {
    let x = place.centre().x;
    let notch = back + (tip - back) * 0.19;
    let half = [pt(x, tip), pt(x + 16.0, back), pt(x, notch)];
    canvas.polygon(&half, ARROW);
    let other = [pt(x, tip), pt(x, notch), pt(x - 16.0, back)];
    canvas.polygon(&other, ARROW);
}
