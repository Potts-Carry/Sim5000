// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The panes of the multi-function display, and which controller works on which: 02537-03a, section 1.2.
//!
//! The only pane yet is 'Navigation Map', so each side has one. No flight display has a pane, so the selector of
//! a controller has nowhere else to go.

use crate::crew::Side;
use crate::map::{Map, Told};

/// The panes beside the engine indications.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panes {
    /// The map of the left and of the right controller. Each has its own settings, and keeps them while the
    /// other has the whole room.
    maps: [Map; 2],
    /// The side that has the one large pane of Full Mode. None in Half Mode, where each side has a pane.
    pub full: Option<Side>,
}

/// How the panes stand for one of the controllers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// Half Mode: it has a pane, and the other one too.
    Half,
    /// Full Mode: it has the one large pane.
    Full,
    /// Full Mode: the other one has it.
    Other,
}

impl Panes {
    /// Those of a display that has just got its power: Half Mode. The original says it of the ground; that it is
    /// the same in the air is assumed.
    pub const START: Self = Self {
        maps: [Map::START; 2],
        full: None,
    };

    /// Goes on to what the units have `told`. A map that is not shown goes on as well.
    pub fn step(&mut self, told: Told) {
        for map in &mut self.maps {
            map.step(told);
        }
    }

    /// The map that the controller of `side` works on. None while the other one has the whole room.
    #[must_use]
    pub fn map(&self, side: Side) -> Option<&Map> {
        self.has(side).then(|| side.of(self.maps.each_ref()))
    }

    /// That map, to change it.
    pub fn map_mut(&mut self, side: Side) -> Option<&mut Map> {
        self.has(side).then(|| side.of(self.maps.each_mut()))
    }

    /// How they stand for the controller of `side`.
    #[must_use]
    pub fn layout(&self, side: Side) -> Layout {
        match self.full {
            None => Layout::Half,
            Some(full) if full == side => Layout::Full,
            Some(_) => Layout::Other,
        }
    }

    fn has(&self, side: Side) -> bool {
        self.layout(side) != Layout::Other
    }
}

#[cfg(test)]
mod tests;
