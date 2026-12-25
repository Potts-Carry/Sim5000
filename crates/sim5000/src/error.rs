// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Why a display cannot be drawn.

use sim_glass::GlassError;
use sim5000_avionics::scales::ScalesError;

/// Why a display cannot be drawn.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum DisplayError {
    /// The letters in the build cannot be read, or a scene is refused.
    #[error(transparent)]
    Glass(#[from] GlassError),
    /// The table of the scales cannot be read.
    #[error(transparent)]
    Scales(#[from] ScalesError),
}
