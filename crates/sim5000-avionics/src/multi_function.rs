// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the multi-function display knows.

use crate::panes::Panes;
use crate::strip::EngineStrip;

/// The multi-function display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MultiFunction {
    /// The engine indications.
    pub strip: EngineStrip,
    /// What is beside them.
    pub panes: Panes,
}
