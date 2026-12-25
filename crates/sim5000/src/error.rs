// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Why a display cannot be drawn.

use sim_glass::GlassError;
use sim5000_avionics::scales::{Mark, Scale, ScalesError};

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
    /// The table of the scales has no line of this kind, or one without the end that is drawn by.
    #[error("the table of the scales does not say all of {mark:?} for {scale:?}")]
    NoMarks {
        /// The scale.
        scale: Scale,
        /// The kind of mark.
        mark: Mark,
    },
}
