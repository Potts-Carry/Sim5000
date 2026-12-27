// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page of a touchscreen controller: its five zones, with the communication bar and the title.
//!
//! The label bar is empty until it has something to show. Places and
//! colours are derived: measured in 02537-03a#fig-4-20, to about a unit. What is assumed says so.

mod buttons;
mod communication;
mod keypad;
mod map_settings;
mod messages;
mod minimums;
mod modes;
mod number_field;
mod plate;
mod speeds;
mod tiles;
mod time_pad;
mod timer;

use sim_glass::{
    Canvas, CanvasBuffers, FaceId, Faces, Keep, LayerId, Rect, Rgba8, SceneSlot, Sheet, Text,
    Theme, UnitFrame, pt,
};
use sim5000_avionics::controller::{
    Button, Controller, HEIGHT, NumberEntry, Page, Screen, WIDTH, Zone,
};

use crate::DisplayError;
use crate::colours::WHITE;

/// The whole screen.
const SCREEN: Rect = Rect::new(0.0, 0.0, WIDTH as f32, HEIGHT as f32);
/// The line round the title in the middle of its foot, and at the ends of that and up both sides.
const TITLE_EDGE: [Rgba8; 2] = [Rgba8::rgb(211, 227, 238), Rgba8::rgb(67, 119, 136)];
/// The middle and the ends of the ground of the title.
const TITLE_GROUND: [Rgba8; 2] = [Rgba8::rgb(0, 77, 115), Rgba8::rgb(42, 46, 55)];
/// The ground of the contents at its top and at its foot.
const CONTENTS: [Rgba8; 2] = [Rgba8::rgb(43, 56, 64), Rgba8::rgb(44, 49, 50)];
/// The ground of the button bar at its top and at its foot.
const BUTTONS: [Rgba8; 2] = [Rgba8::rgb(67, 87, 94), Rgba8::rgb(47, 74, 81)];
/// The ground of the label bar, and the lines that divide it.
const LABELS: [Rgba8; 2] = [Rgba8::rgb(173, 188, 195), Rgba8::rgb(45, 62, 69)];
/// Where these lines are. They part the labels of the joystick, the middle knob and the right knobs.
const DIVIDERS: [f32; 2] = [153.3, 327.0];

/// Where a zone is.
const fn place(zone: Zone) -> Rect {
    let (top, foot) = match zone {
        Zone::Communication => (0.0, 125.0),
        Zone::Title => (125.0, 146.0),
        Zone::Contents => (146.0, 538.0),
        Zone::Buttons => (538.0, 605.0),
        Zone::Labels => (605.0, 640.0),
    };
    Rect::new(0.0, top, SCREEN.w, foot - top)
}

/// The face of a touchscreen controller, with the memory it draws in. It remembers nothing of the flight.
#[derive(Debug, Clone)]
pub struct ControllerScreen {
    buffers: CanvasBuffers,
}

impl ControllerScreen {
    /// A screen that has drawn nothing yet. It fails when the letters in the build cannot be read.
    pub fn new() -> Result<Self, DisplayError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
        })
    }

    /// The button at a place on the glass of `controller`, in units from the upper left corner. It may be one
    /// that does nothing now: [`Controller::has`].
    #[must_use]
    pub fn button_at(controller: &Controller, at: [f32; 2]) -> Option<Button> {
        let page = controller.page;
        let contents = || match page {
            Page::Of(Screen::Timer) => {
                let place = |button| timer::place(button).map(|place| (button, place));
                below(Button::TIMER.into_iter().filter_map(place), at)
            }
            Page::Of(Screen::Minimums) | Page::Minimums { .. } => minimums::button_at(at),
            Page::Source { .. } => below(minimums::places(), at),
            Page::Of(Screen::SpeedBugs(phase)) => below(speeds::places(phase), at),
            Page::Speed { .. } => time_pad::button_at(at),
            Page::Of(Screen::MapSettings) => {
                map_settings::is_orientation(at).then_some(Button::Orientation)
            }
            Page::Orientation => below(map_settings::places(), at),
            Page::Of(screen) => {
                let tile = |(function, place)| (Button::Function(function), place);
                below(tiles::places(screen).map(tile), at)
            }
            Page::Transponder { .. } => below(modes::places(), at),
            Page::Code { .. } => keypad::button_at(at),
            Page::Time { .. } => time_pad::button_at(at),
            Page::Messages { .. } => None,
        };
        let bars = buttons::places(page).chain(communication::places());
        // 'Full' and 'Half' have one place.
        let bars = bars.filter(|(button, _)| controller.is_there(*button));
        let found = below(bars, at).or_else(contents);
        found.filter(|button| controller.is_there(*button))
    }

    /// The frame of `controller`, [`WIDTH`] by [`HEIGHT`] units large. How many pixels a unit has is the
    /// host's choice, but a host never stretches it: where the glass has another shape a strip stays empty.
    ///
    /// Without a frame the host has to make the screen dark: the last one would show frequencies that may
    /// have changed.
    pub fn frame(&mut self, controller: &Controller) -> Result<UnitFrame, DisplayError> {
        let scene = self.buffers.scene(|canvas| {
            canvas.layer(LayerId::Background);
            ground(canvas);
            title(canvas, controller.title());
            match controller.page {
                Page::Of(Screen::Timer) => timer::draw(canvas, controller.timer),
                Page::Of(Screen::Minimums) => {
                    minimums::draw(canvas, controller, NumberEntry::Present);
                }
                Page::Minimums { entry } => minimums::draw(canvas, controller, entry),
                Page::Of(Screen::SpeedBugs(phase)) => speeds::draw(canvas, controller, phase),
                Page::Speed { speed, entry } => {
                    time_pad::draw_speed(canvas, controller, speed, entry);
                }
                Page::Source { entry } => {
                    minimums::draw(canvas, controller, entry);
                    minimums::window(canvas, controller.minimums.source());
                }
                Page::Of(Screen::MapSettings) => map_settings::draw(canvas, controller),
                Page::Orientation => {
                    map_settings::draw(canvas, controller);
                    map_settings::window(canvas, controller);
                }
                Page::Of(screen) => tiles::draw(canvas, screen, controller),
                Page::Messages { above, .. } => {
                    messages::draw(canvas, &controller.messages, above);
                }
                Page::Transponder { .. } => modes::draw(canvas, controller),
                Page::Code { entry, .. } => keypad::draw(canvas, controller, entry),
                Page::Time { entry } => time_pad::draw(canvas, controller, entry),
            }
            let is_of_pane = matches!(
                controller.page,
                Page::Of(Screen::MapSettings) | Page::Orientation
            );
            if is_of_pane && controller.is_shut_out() {
                map_settings::shut_out(canvas);
            }
            buttons::draw(canvas, controller);
            communication::draw(canvas, controller);
        })?;
        let sheet = Sheet {
            maps: Vec::new(),
            scenes: vec![SceneSlot {
                rect: SCREEN,
                scene,
                keep: Keep::Always,
            }],
        };
        Ok(UnitFrame {
            size: [WIDTH, HEIGHT],
            brightness: 1.0,
            sheets: [sheet, Sheet::default()],
        })
    }
}

/// Whether this place is on the button that is here.
fn is_in(place: Rect, [x, y]: [f32; 2]) -> bool {
    (place.x..=place.right()).contains(&x) && (place.y..=place.bottom()).contains(&y)
}

/// The first of these buttons that is at this place.
fn below(mut all: impl Iterator<Item = (Button, Rect)>, at: [f32; 2]) -> Option<Button> {
    all.find(|(_, place)| is_in(*place, at))
        .map(|(button, _)| button)
}

/// White words with small letters. The face of the flight instruments has none: it is for figures and for
/// words in capitals.
const fn words(size: f32) -> Text {
    Text::new(FaceId::Regular, size, WHITE)
}

/// The ground of every zone but the communication bar, which draws its own.
fn ground(canvas: &mut Canvas<'_>) {
    let (title, contents) = (place(Zone::Title), place(Zone::Contents));
    let page = Rect::new(0.0, title.y, SCREEN.w, title.h + contents.h);
    canvas.shade(page, CONTENTS[0], CONTENTS[1]);
    shade(canvas, place(Zone::Buttons), BUTTONS);
    let labels = place(Zone::Labels);
    canvas.fill(labels, LABELS[0]);
    for x in DIVIDERS {
        canvas.line(pt(x, labels.y), pt(x, labels.bottom()), 1.5, LABELS[1]);
    }
}

/// Fills `ground` from the first colour at its top to the second at its foot, in steps too small to
/// be seen.
fn shade(canvas: &mut Canvas<'_>, ground: Rect, [top, foot]: [Rgba8; 2]) {
    /// How high a step is, at most.
    const STEP: f32 = 2.0;
    let steps = (ground.h / STEP).ceil().max(1.0) as u8;
    for step in 0..steps {
        let [from, to] = [step, step.saturating_add(1)].map(|of| f32::from(of) / f32::from(steps));
        let part = Rect::new(
            ground.x,
            ground.y + ground.h * from,
            ground.w,
            ground.h * (to - from),
        );
        canvas.fill(part, Theme::mix(top, foot, (from + to) / 2.0));
    }
}

/// The title in its tab below the communication bar.
fn title(canvas: &mut Canvas<'_>, name: &str) {
    /// Half the width of the tab at its top and at its foot.
    const HALF: [f32; 2] = [118.0, 107.0];
    /// Strips in which the ground becomes darker from the middle to each end.
    const STRIPS: u8 = 12;
    let zone = place(Zone::Title);
    let (middle, top, foot) = (SCREEN.w / 2.0, zone.y, zone.bottom());
    let across = |half: [f32; 2]| {
        [
            pt(middle - half[0], top),
            pt(middle - half[1], foot),
            pt(middle + half[1], foot),
            pt(middle + half[0], top),
        ]
    };
    // From the ends to the middle, each strip over the one before.
    for strip in (1..=STRIPS).rev() {
        let part = f32::from(strip) / f32::from(STRIPS);
        let colour = Theme::mix(TITLE_GROUND[0], TITLE_GROUND[1], part);
        canvas.polygon(&across(HALF.map(|half| half * part)), colour);
    }
    for side in [-1.0, 1.0] {
        let sides = [
            pt(middle + side * HALF[0], top),
            pt(middle + side * HALF[1], foot),
        ];
        canvas.path(&sides, 1.5, TITLE_EDGE[1]);
        for strip in 0..STRIPS {
            let [from, to] = [strip, strip.saturating_add(1)].map(|of| {
                let far = HALF[1] * f32::from(of) / f32::from(STRIPS);
                pt(middle + side * far, foot)
            });
            let part = (f32::from(strip) + 0.5) / f32::from(STRIPS);
            let colour = Theme::mix(TITLE_EDGE[0], TITLE_EDGE[1], part);
            canvas.line(from, to, 1.5, colour);
        }
    }
    canvas.text(pt(middle, top + 9.0), words(13.0), name);
}

#[cfg(test)]
mod tests;
