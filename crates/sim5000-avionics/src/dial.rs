// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The round scale of an engine value: where its pointer stands, and which part of it is a caution.
//!
//! Scale and limits belong to the aircraft and its engines.

/// The limits of a value, as the aircraft has them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// From here on it is in its normal range.
    pub normal_from: f64,
    /// From here on it asks for caution.
    pub caution_from: f64,
    /// From here on it is a warning.
    pub warning_from: f64,
}

/// What a value means by the limits of the aircraft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    /// The scale says nothing about it.
    Plain,
    /// The normal range.
    Normal,
    /// It asks for caution.
    Caution,
    /// A warning.
    Warning,
}

/// A round scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dial {
    /// Values and the angles at which the pointer stands for them, in degrees clockwise from straight up.
    /// Both rise from one to the next, and between two of them the scale is even.
    pub scale: &'static [[f64; 2]],
    /// The limits, where they are known.
    pub limits: Option<Limits>,
}

/// The speed of the fan in per cent, as 02537-03a#s3-1 shows it.
///
/// The scale goes through the places at which the pointers stand in its figures: 58, 78 and 90, and the bug at
/// 92. Its ends are assumed, and so are the limits: they are where the colours begin on this scale in
/// 02537-03a#fig-3-2. The original calls its values an example, so they are the limits of no aircraft.
pub const FAN: Dial = Dial {
    scale: &[
        [0.0, -120.0],
        [58.0, -20.0],
        [78.0, 20.0],
        [92.0, 64.5],
        [110.0, 120.0],
    ],
    limits: Some(Limits {
        normal_from: 12.5,
        caution_from: 100.3,
        warning_from: 102.7,
    }),
};

impl Dial {
    /// The angle of the pointer for `value`, in degrees clockwise from straight up. None beyond the ends of
    /// the scale.
    #[must_use]
    pub fn degrees(&self, value: f64) -> Option<f64> {
        self.scale.windows(2).find_map(|part| {
            let [[low, from], [high, to]] = part else {
                return None;
            };
            let share = (value - low) / (high - low);
            (0.0..=1.0)
                .contains(&share)
                .then_some(from + share * (to - from))
        })
    }

    /// What `value` means. Without limits nothing is known of it.
    #[must_use]
    pub fn band(&self, value: f64) -> Band {
        match self.limits {
            Some(limits) if value >= limits.warning_from => Band::Warning,
            Some(limits) if value >= limits.caution_from => Band::Caution,
            Some(limits) if value >= limits.normal_from => Band::Normal,
            _ => Band::Plain,
        }
    }

    /// The bands of the scale from its lower end on, with the angles from which and to which each goes.
    pub fn bands(&self) -> impl Iterator<Item = (Band, [f64; 2])> {
        let ends = self.scale.first().zip(self.scale.last());
        let [first, last] = ends.map_or([0.0; 2], |([_, first], [_, last])| [*first, *last]);
        let begins = |limit: fn(Limits) -> f64| {
            let at = self.limits.map(limit);
            at.map_or(last, |at| self.degrees(at).unwrap_or(last))
        };
        let normal = begins(|limits| limits.normal_from);
        let caution = begins(|limits| limits.caution_from);
        let warning = begins(|limits| limits.warning_from);
        [
            (Band::Plain, [first, normal]),
            (Band::Normal, [normal, caution]),
            (Band::Caution, [caution, warning]),
            (Band::Warning, [warning, last]),
        ]
        .into_iter()
        .filter(|(_, [from, to])| from < to)
    }
}

#[cfg(test)]
mod tests;
