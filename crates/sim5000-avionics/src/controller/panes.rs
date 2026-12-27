// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which panes the multi-function display has, as a controller chooses it: 02537-03a, section 1.2.

use super::{Button, Controller, Function};
use crate::crew::Side;
use crate::panes::{Layout, Panes};

impl Controller {
    /// Whether the other controller has the one large pane, so that this one has none to work on.
    #[must_use]
    pub fn is_shut_out(&self) -> bool {
        self.layout == Some(Layout::Other)
    }

    /// Whether a touch of `function` only brings up its pane again. The other controller loses Full Mode then:
    /// SYS-162.
    pub(super) fn brings_pane(&self, function: Function) -> bool {
        function == Function::Map && self.is_shut_out()
    }

    /// Does what a touch of `button` does to the `panes`, as the controller of `side`.
    pub(super) fn arrange(&self, button: Button, side: Side, panes: &mut Panes) {
        match button {
            Button::Full => panes.full = Some(side),
            Button::Half => panes.full = None,
            Button::Function(function) if self.brings_pane(function) => panes.full = None,
            Button::Align(orientation) => {
                if let Some(map) = panes.map_mut(side) {
                    map.orientation = orientation;
                }
            }
            _ => {}
        }
    }
}
