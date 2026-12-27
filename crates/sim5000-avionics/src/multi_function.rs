// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the multi-function display knows.

use crate::map::Map;
use crate::strip::EngineStrip;

/// The multi-function display. Its one pane is the map until the crew can choose another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MultiFunction {
    /// The engine indications.
    pub strip: EngineStrip,
    /// The pane 'Navigation Map'.
    pub map: Map,
}
