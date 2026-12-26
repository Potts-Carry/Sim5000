// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where all of the strip stands, in each of its two forms.

use sim_glass::{Point, Rect, pt};

/// The measures of a form of the strip, in units from its upper left corner.
pub(crate) struct Places {
    /// All of it.
    pub(super) whole: Rect,
    /// The lines between its parts.
    pub(super) lines: &'static [[Point; 2]],
    /// The middle between the two engines, where the names of their values stand.
    pub(super) names: f32,
    /// Middles of the dials.
    pub(super) dials: [f32; 2],
    /// How high the name and the middle of the dials of the fans stand, and those of the turbines.
    pub(super) fan: [f32; 2],
    pub(super) turbine: [f32; 2],
    pub(super) dial: DialSize,
    /// Right ends of the figures below the dials, and how wide their room is.
    pub(super) figures: [f32; 2],
    pub(super) room: f32,
    /// How high the four lines of figures stand.
    pub(super) rows: [f32; 4],
    pub(super) air: Air,
    pub(super) fuel: Fuel,
}

/// How large a dial is.
#[derive(Clone, Copy)]
pub(super) struct DialSize {
    /// Of its scale and its pointer, against those of the multi-function display.
    pub(super) scale: f32,
    /// How far below the middle the box with the figures begins, how wide and how high it is.
    pub(super) below: f32,
    pub(super) wide: f32,
    pub(super) high: f32,
    /// Height of the figures.
    pub(super) figures: f32,
}

/// The temperatures of the air.
pub(super) struct Air {
    /// The left end of the names, and the right end of the figures.
    pub(super) names: f32,
    pub(super) figures: f32,
    /// How high name and figures stand, for each temperature from the top.
    pub(super) rows: [[f32; 2]; 3],
}

/// The fuel.
pub(super) struct Fuel {
    /// The middle between the two tanks, and those of the tanks.
    pub(super) middle: f32,
    pub(super) tanks: [f32; 2],
    /// How high its title stands, and the name of the temperatures with their figures.
    pub(super) title: f32,
    pub(super) temperatures: [f32; 2],
    /// Where the name and the unit of all fuel stand, and its box.
    pub(super) name: Point,
    pub(super) unit: Point,
    pub(super) all: Rect,
    /// How high the line from there to the tanks branches.
    pub(super) branch: f32,
    /// The upper edge, the width and the height of the box of a tank.
    pub(super) boxes: [f32; 3],
}

/// On the multi-function display: measured in 02537-03a#fig-3-2, with the width from 02537-03a#fig-3-1.
pub(crate) const NORMAL: Places = Places {
    whole: Rect::new(0.0, 0.0, 418.0, 764.5),
    lines: &[
        [pt(0.0, 530.7), pt(418.0, 530.7)],
        [pt(0.0, 764.5), pt(418.0, 764.5)],
        [pt(163.9, 530.7), pt(163.9, 764.5)],
    ],
    names: 209.2,
    dials: [100.2, 319.3],
    fan: [24.2, 130.4],
    turbine: [226.9, 288.1],
    dial: DialSize {
        scale: 1.0,
        below: 39.1,
        wide: 110.0,
        high: 36.3,
        figures: 27.6,
    },
    figures: [133.7, 343.8],
    room: 80.0,
    rows: [395.2, 432.0, 469.3, 506.7],
    air: Air {
        names: 13.6,
        figures: 142.0,
        rows: [[580.6, 578.6], [646.5, 644.4], [712.8, 710.8]],
    },
    fuel: Fuel {
        middle: 292.2,
        tanks: [213.4, 370.0],
        title: 555.0,
        temperatures: [724.4, 722.3],
        name: pt(213.6, 591.2),
        unit: pt(366.1, 591.5),
        all: Rect::new(245.7, 572.0, 91.6, 33.2),
        branch: 623.1,
        boxes: [654.1, 75.6, 33.5],
    },
};

/// Beside the flight instruments of a display in reversion: measured in 02537-03a#fig-3-3, with the width of
/// the whole from 02537-03a#fig-3-12. Below the air and the fuel is the place of the crew alerts.
pub(crate) const CONDENSED: Places = Places {
    whole: Rect::new(0.0, 0.0, 748.8, 424.5),
    lines: &[
        [pt(360.3, 0.0), pt(360.3, 424.5)],
        [pt(360.3, 181.2), pt(748.8, 181.2)],
        [pt(514.1, 0.0), pt(514.1, 181.2)],
    ],
    names: 179.6,
    dials: [89.0, 270.3],
    fan: [32.9, 90.1],
    turbine: [169.0, 209.8],
    dial: DialSize {
        scale: 0.898,
        below: 31.1,
        wide: 94.7,
        high: 30.0,
        figures: 22.3,
    },
    figures: [72.9, 344.8],
    // As much as there is at the left of the first ones.
    room: 74.9,
    rows: [310.9, 343.0, 374.3, 406.6],
    air: Air {
        names: 368.5,
        figures: 497.7,
        rows: [[36.9, 35.3], [88.3, 86.5], [139.8, 137.4]],
    },
    fuel: Fuel {
        middle: 634.3,
        tanks: [561.4, 706.2],
        title: 17.8,
        temperatures: [162.6, 160.2],
        name: pt(561.6, 54.1),
        unit: pt(702.2, 53.6),
        all: Rect::new(595.8, 35.0, 76.1, 33.7),
        branch: 83.6,
        boxes: [104.5, 76.1, 33.7],
    },
};
