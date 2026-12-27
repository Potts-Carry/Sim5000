// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The colours of the flight instruments and the engine indications.
//!
//! The figures of the guide are made for print, which dulls a pure colour and lifts black to a dark
//! grey, so a colour there gives its name and not its value. Sky and ground are the exception: they are
//! as measured in print, and the screen may be purer. Values that no figure of the guide gives are
//! assumed: they were measured in a picture of the same kind of display that is not cited here.

use sim_glass::Rgba8;

/// Lines, figures and symbols.
pub const WHITE: Rgba8 = Rgba8::rgb(255, 255, 255);
/// Edges and the ground of a box.
pub const BLACK: Rgba8 = Rgba8::rgb(0, 0, 0);
/// The shaded side of the symbol of the aircraft: 02537-03a#fig-2-8.
pub const SHADED: Rgba8 = Rgba8::rgb(143, 143, 155);
/// The sky well above the horizon: 02537-03a#fig-2-1 and #fig-2-2; #fig-2-8 has 1, 82, 164.
pub const SKY: Rgba8 = Rgba8::rgb(1, 86, 167);
/// The sky just above the horizon: 02537-03a#fig-2-1; #fig-2-8 is within nine of it.
pub const SKY_LOW: Rgba8 = Rgba8::rgb(89, 130, 194);
/// The ground just below the horizon: 02537-03a#fig-2-1; #fig-2-8 is within nine of it.
pub const GROUND_FAR: Rgba8 = Rgba8::rgb(167, 95, 41);
/// The ground well below the horizon: 02537-03a#fig-2-1 and #fig-2-2.
pub const GROUND: Rgba8 = Rgba8::rgb(101, 67, 32);
/// Over sky and ground, beneath a tape: 02537-03a#fig-2-59. How dense it is is assumed, and here it is
/// even, while the original is graded.
pub const FILM: Rgba8 = Rgba8::rgba(0, 0, 0, 89);
/// The edge of a tape: 02537-03a#fig-7-18.
pub const TAPE_EDGE: Rgba8 = Rgba8::rgba(110, 150, 198, 128);
/// Figures on a tape, paler than those of a pointer: 02537-03a#fig-7-18.
pub const TAPE_FIGURE: Rgba8 = Rgba8::rgb(206, 220, 240);
/// What the crew has set.
pub const CYAN: Rgba8 = Rgba8::rgb(0, 255, 255);
/// What the right controller works on, as measured in print: 02537-03a#fig-1-16.
pub const PURPLE: Rgba8 = Rgba8::rgb(83, 93, 155);
/// What the crew has prepared and what does not act yet: 02537-03a#fig-2-11.
pub const GREY: Rgba8 = Rgba8::rgb(170, 170, 170);
/// The track, and where a turn leads.
pub const MAGENTA: Rgba8 = Rgba8::rgb(255, 0, 255);
/// A white mark behind the letters over it, which lets the sky through: measured in 02537-03a#fig-2-63.
pub const BEHIND: Rgba8 = Rgba8::rgba(255, 255, 255, 80);
/// The field in the sign for a new message, at the top and at the foot: 02537-03a#fig-1-26.
pub const SIGN: Rgba8 = Rgba8::rgb(178, 230, 245);
pub const SIGN_LOW: Rgba8 = Rgba8::rgb(0, 148, 190);
/// Over the ground, beneath the compass: 02537-03a#fig-2-29. How dense it is is assumed.
pub const CARD: Rgba8 = Rgba8::rgba(27, 27, 27, 107);
/// The ground of a box over the instruments, which lets a little through: 02537-03a#fig-2-59. How much is
/// assumed.
pub const BOX: Rgba8 = Rgba8::rgba(23, 28, 36, 222);
/// A value of an engine or of the fuel in its normal range: 02537-03a#s3-1.
pub const GREEN: Rgba8 = Rgba8::rgb(0, 255, 0);
/// The cross over a value without which the aircraft cannot be flown by the display.
pub const RED: Rgba8 = Rgba8::rgb(255, 0, 0);
/// The cross over any other value.
pub const AMBER: Rgba8 = Rgba8::rgb(255, 255, 0);
