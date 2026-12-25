// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The colours of the flight instruments.
//!
//! The figures of the guide are made for print, which dulls a pure colour and lifts black to a dark
//! grey, so a colour there gives its name and not its value. Values that no
//! figure of the guide gives are assumed: they were measured in a picture of the same kind of display
//! that is not cited here.

use sim_glass::Rgba8;

/// Lines, figures and symbols.
pub const WHITE: Rgba8 = Rgba8::rgb(255, 255, 255);
/// Edges and the ground of a box.
pub const BLACK: Rgba8 = Rgba8::rgb(0, 0, 0);
/// The shaded side of the symbol of the aircraft: 02537-03a#fig-2-8.
pub const SHADED: Rgba8 = Rgba8::rgb(143, 143, 155);
/// The sky well above the horizon. Assumed, as are the next three.
pub const SKY: Rgba8 = Rgba8::rgb(0, 51, 255);
/// The sky at the horizon.
pub const SKY_LOW: Rgba8 = Rgba8::rgb(103, 137, 233);
/// The ground at the horizon.
pub const GROUND_FAR: Rgba8 = Rgba8::rgb(160, 96, 1);
/// The ground well below the horizon.
pub const GROUND: Rgba8 = Rgba8::rgb(84, 53, 9);
/// Over sky and ground, beneath a tape: 02537-03a#fig-2-59. How dense it is is assumed, and here it is
/// even, while the original is graded.
pub const FILM: Rgba8 = Rgba8::rgba(0, 0, 0, 89);
/// The edge of a tape: 02537-03a#fig-7-18.
pub const TAPE_EDGE: Rgba8 = Rgba8::rgba(110, 150, 198, 128);
/// Figures on a tape, paler than those of a pointer: 02537-03a#fig-7-18.
pub const TAPE_FIGURE: Rgba8 = Rgba8::rgb(206, 220, 240);
/// What the crew has set.
pub const CYAN: Rgba8 = Rgba8::rgb(0, 255, 255);
/// The track, and where a turn leads.
pub const MAGENTA: Rgba8 = Rgba8::rgb(255, 0, 255);
/// Over the ground, beneath the compass: 02537-03a#fig-2-29. How dense it is is assumed.
pub const CARD: Rgba8 = Rgba8::rgba(27, 27, 27, 107);
/// The ground of a box over the instruments, which lets a little through: 02537-03a#fig-2-59. How much is
/// assumed.
pub const BOX: Rgba8 = Rgba8::rgba(23, 28, 36, 222);
/// The cross over a value without which the aircraft cannot be flown by the display.
pub const RED: Rgba8 = Rgba8::rgb(255, 0, 0);
/// The cross over any other value.
pub const AMBER: Rgba8 = Rgba8::rgb(255, 255, 0);
