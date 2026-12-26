// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The communication bar: audio, the first radio, microphone and monitor, the second radio, and the
//! transponder or the button of the traffic map.
//!
//! What nobody tells is crossed out, as 02537-03a#fig-4-139 has it for a radio and 02537-03a#tab-1-5 for the
//! transponder. A frequency is never made up.

use avionics_base::readings::{Radio, Reading, State};
use avionics_base::transponder::{Mode, Working};
use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim5000_avionics::controller::{
    BarEnd, Button, Channel, Com, Communication, Controller, Zone, bar_end,
};

use super::plate::{self, Parted, Tone};
use super::{place, shade, words};
use crate::colours::{AMBER, BLACK, CYAN, GREEN, WHITE};
use crate::missing::Missing;

/// The ground of the bar from its top to its foot: how far down, and the colour there.
const GROUND: [(f32, Rgba8); 4] = [
    (0.0, Rgba8::rgb(70, 118, 138)),
    (30.0, Rgba8::rgb(108, 151, 167)),
    (60.0, Rgba8::rgb(146, 173, 184)),
    (125.0, Rgba8::rgb(163, 188, 195)),
];
/// The frames of the buttons, from left to right.
const AUDIO: Rect = frame(1.0, 79.0);
const RADIOS: [Rect; 2] = [frame(86.5, 197.5), frame(282.0, 393.5)];
const VOICES: Rect = frame(204.0, 277.0);
const END: Rect = frame(400.0, 478.0);
/// Middles of the lines of a radio: its name, what is active, the name of what is standby, and that.
const LINES: [[f32; 2]; 2] = [[14.7, 40.0], [83.8, 105.0]];
/// Height of the letters of a name.
const NAME: f32 = 12.0;
/// Height of the figures of a frequency, and the room that they have.
const FIGURES: f32 = 24.0;
const ROOM: f32 = 92.0;

const fn frame(left: f32, right: f32) -> Rect {
    Rect::new(left, 1.0, right - left, 123.0)
}

/// Letters of a name.
const fn name(colour: Rgba8) -> Text {
    Text::new(FaceId::Flight, NAME, colour)
}

/// The buttons of the bar that lead somewhere, on a controller whose bar ends with the transponder: its mode
/// above its code.
pub(super) fn places() -> impl Iterator<Item = (Button, Rect)> {
    let half = |button, top| (button, Rect::new(END.x, END.y + top, END.w, END.h / 2.0));
    [
        half(Button::Transponder, 0.0),
        half(Button::Code, END.h / 2.0),
    ]
    .into_iter()
}

/// Draws the bar.
pub(super) fn draw(canvas: &mut Canvas<'_>, controller: &Controller) {
    let bar = place(Zone::Communication);
    for (from, to) in GROUND.iter().zip(GROUND.iter().skip(1)) {
        let part = Rect::new(bar.x, bar.y + from.0, bar.w, to.0 - from.0);
        shade(canvas, part, [from.1, to.1]);
    }
    let told = &controller.communication;
    audio(canvas);
    let radios = Com::ALL.into_iter().zip(&told.radios).zip(RADIOS);
    for (((com, radio), frame), label) in radios.zip(["COM1", "COM2"]) {
        self::radio(canvas, frame, label, com, radio, told);
    }
    voices(canvas, told);
    match bar_end(controller.works_on) {
        BarEnd::Transponder => transponder(canvas, told),
        BarEnd::TrafficMap => traffic_map(canvas),
    }
}

/// The buttons for the audio panel and the intercom.
fn audio(canvas: &mut Canvas<'_>) {
    plate::draw(canvas, AUDIO, Parted::Arch, Tone::Plain);
    let middle = AUDIO.centre().x;
    for (y, said) in [(23.0, "Audio &"), (42.0, "Radios"), (89.5, "Intercom")] {
        canvas.text_within(pt(middle, y), words(11.5), AUDIO.w - 14.0, said);
    }
}

/// A radio: the frequency on which it works above the one that it changes to.
fn radio(
    canvas: &mut Canvas<'_>,
    frame: Rect,
    label: &str,
    com: Com,
    radio: &Radio,
    told: &Communication,
) {
    plate::draw(canvas, frame, Parted::Notch, Tone::Plain);
    let channels = [radio.active, radio.standby].map(|tuned| Channel::new(tuned, told.spacing));
    let inside = frame.inset(5.0);
    if channels == [None, None] {
        crossed(canvas, inside);
    } else {
        change_places(canvas, frame.centre().x);
    }
    let is = |other: Option<Com>| other == Some(com);
    let colours = [
        if is(told.microphone) { GREEN } else { WHITE },
        if is(told.tuned) { CYAN } else { WHITE },
    ];
    let names = [label, "STBY"];
    for (((channel, colour), words), line) in channels.iter().zip(colours).zip(names).zip(LINES) {
        let [named, figures] = line;
        canvas.text(pt(frame.x + 5.5, named), name(WHITE).left(), words);
        let right = frame.right() - 10.0;
        if let Some(channel) = channel {
            // The guide shows three decimals in narrower letters. Here they become smaller.
            let style = Text::new(FaceId::Flight, FIGURES, colour).right();
            canvas.text_within(pt(right, figures), style, ROOM, &channel.to_string());
        } else if channels != [None, None] {
            crossed(canvas, Rect::new(right - ROOM, figures - 13.0, ROOM, 26.0));
        }
    }
}

/// The arrow in the notch: a touch makes the two frequencies change places.
fn change_places(canvas: &mut Canvas<'_>, x: f32) {
    canvas.line(pt(x, 58.0), pt(x, 66.0), 2.5, WHITE);
    for (tip, back) in [(54.0, 59.5), (70.0, 64.5)] {
        canvas.polygon(&[pt(x - 6.5, back), pt(x, tip), pt(x + 6.5, back)], WHITE);
    }
}

/// On which radio the crew talks, and which ones it hears.
///
/// The guide shows an arrow to the first radio only. That the one to the second is its image is assumed.
fn voices(canvas: &mut Canvas<'_>, told: &Communication) {
    plate::draw(canvas, VOICES, Parted::Level, Tone::Plain);
    let middle = VOICES.centre().x;
    let talks = told.microphone.map(|on| Com::ALL.map(|com| com == on));
    for (label, y, shown, arrows) in [("MIC", 14.6, talks, 39.0), ("MON", 105.5, told.heard, 81.0)]
    {
        canvas.text(pt(middle, y), name(WHITE), label);
        let Some(shown) = shown else {
            crossed(canvas, Rect::new(middle - 26.0, arrows - 12.0, 52.0, 24.0));
            continue;
        };
        for ((side, number), is_on) in [(-1.0, "1"), (1.0, "2")].into_iter().zip(shown) {
            if is_on {
                let [tip, back] = [22.0, 1.5].map(|far| middle + side * far);
                let corners = [
                    pt(back, arrows - 12.0),
                    pt(tip, arrows),
                    pt(back, arrows + 12.0),
                ];
                canvas.polygon(&corners, GREEN);
                let letters = Text::new(FaceId::Flight, 11.0, BLACK);
                canvas.text(pt(middle + side * 7.0, arrows), letters, number);
            }
        }
    }
}

/// The transponder: its mode above its code.
fn transponder(canvas: &mut Canvas<'_>, told: &Communication) {
    plate::draw(canvas, END, Parted::Arch, Tone::Brown);
    let (middle, set) = (END.centre().x - 1.0, &told.transponder);
    let label = format!("XPDR{}", told.transponder_number);
    let failed = |state| matches!(state, State::Failed(_));
    let has_failed = failed(set.code.state()) || failed(set.mode.state());
    let colour = if has_failed { AMBER } else { CYAN };
    canvas.text(pt(middle, 14.6), name(colour), &label);
    if has_failed {
        canvas.text(pt(middle, 38.5), name(AMBER), "FAIL");
    } else if let Some(mode) = set.mode.known() {
        canvas.text(pt(middle, 38.5), name(CYAN), mode_name(mode));
    } else {
        crossed(canvas, Rect::new(middle - 28.0, 28.0, 56.0, 21.0));
    }
    let Some(code) = set.code.known().filter(|_| !has_failed) else {
        return crossed(canvas, Rect::new(middle - 32.0, 90.0, 64.0, 26.0));
    };
    let figures: String = code.digits().iter().map(u8::to_string).collect();
    let colour = if is_silent(set.mode, set.working) {
        CYAN
    } else {
        GREEN
    };
    let style = Text::new(FaceId::Flight, 22.0, colour);
    canvas.text_within(pt(middle + 2.0, 103.6), style, 66.0, &figures);
    if set.identifying.known() == Some(true) {
        // 02537-03a#fig-4-62.
        canvas.text(pt(middle, 81.0), name(GREEN), "IDENT");
    } else if set.replying.known() == Some(true) {
        let at = pt(462.7, 78.5);
        canvas.disc(at, 7.5, WHITE);
        canvas.text(at, Text::new(FaceId::Flight, 8.5, BLACK), "R");
    }
}

/// How the bar names a mode.
const fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Standby => "STBY",
        Mode::On => "ON",
        Mode::Altitude => "ALT",
    }
}

/// Whether the transponder answers nobody.
fn is_silent(mode: Reading<Mode>, working: Reading<Working>) -> bool {
    mode.known() == Some(Mode::Standby) || working.known() == Some(Working::Standby)
}

/// The button of the traffic map. The guide has it on a flight display's controller and no picture of it, so
/// its place, that of the transponder, and its looks are assumed.
fn traffic_map(canvas: &mut Canvas<'_>) {
    plate::draw(canvas, END, Parted::Level, Tone::Plain);
    for (y, word) in [(29.0, "Traffic"), (89.5, "Map")] {
        canvas.text_within(pt(END.centre().x, y), words(11.5), END.w - 14.0, word);
    }
}

/// The amber field with its cross that stands for what nobody tells.
fn crossed(canvas: &mut Canvas<'_>, field: Rect) {
    Missing::Amber.field(canvas, field);
    Missing::Amber.cross(canvas, field);
}
