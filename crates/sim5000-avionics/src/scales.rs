// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The marks on the scales of the flight instruments: figures, ticks, and how much is in view.
//!
//! The coloured ranges of the airspeed belong to an aircraft and are not here.

use core::fmt;

use crate::table::{TableError, entries};

/// A scale in its unit, in the order of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scale {
    /// Indicated airspeed in knots.
    Airspeed,
    /// Barometric altitude in feet.
    Altitude,
    /// Vertical speed in feet a minute.
    VerticalSpeed,
    /// Pitch in degrees, nose up above zero.
    Pitch,
    /// Bank in degrees, to the right above zero.
    Roll,
    /// Heading in degrees.
    Compass,
    /// The change of heading in six seconds, in degrees, to the right above zero.
    Turn,
    /// The marks around the compass that do not turn, in degrees from its top, to the right above zero.
    CompassEdge,
    /// The same when the map is in the compass. There they are triangles.
    MapCompassEdge,
}

impl Scale {
    fn read(name: &str, unit: &str) -> Option<Self> {
        match (name, unit) {
            ("airspeed", "kt") => Some(Self::Airspeed),
            ("altitude", "ft") => Some(Self::Altitude),
            ("vertical speed", "ft/min") => Some(Self::VerticalSpeed),
            ("pitch", "deg") => Some(Self::Pitch),
            ("roll", "deg") => Some(Self::Roll),
            ("compass", "deg") => Some(Self::Compass),
            ("turn", "deg") => Some(Self::Turn),
            ("compass edge", "deg") => Some(Self::CompassEdge),
            ("map compass edge", "deg") => Some(Self::MapCompassEdge),
            _ => None,
        }
    }
}

/// What a line describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mark {
    /// A figure, or on the compass a letter.
    Label,
    /// A long tick.
    Major,
    /// A short tick.
    Minor,
    /// How much of a moving tape is in view at a time.
    View,
}

impl Mark {
    fn read(word: &str) -> Option<Self> {
        match word {
            "label" => Some(Self::Label),
            "major" => Some(Self::Major),
            "minor" => Some(Self::Minor),
            "view" => Some(Self::View),
            _ => None,
        }
    }
}

/// Marks of one kind at equal distances.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marks<'a> {
    /// The requirements that state them, with a space between.
    pub rows: &'a str,
    /// Whose they are.
    pub scale: Scale,
    /// What they are.
    pub mark: Mark,
    /// From one to the next, counted from zero; of [`Mark::View`] the whole.
    pub every: f32,
    /// The lowest value that has one, if there is an end.
    pub from: Option<f32>,
    /// The highest value that has one, if there is an end.
    pub to: Option<f32>,
}

/// The most marks of one kind that are drawn at a time.
const MOST: usize = 128;

impl Marks<'_> {
    /// The values from `low` to `high` that have such a mark, both with it, from the lowest.
    pub fn between(&self, low: f32, high: f32) -> impl Iterator<Item = f32> + use<> {
        let every = self.every;
        let low = self.from.map_or(low, |from| from.max(low));
        let high = self.to.map_or(high, |to| to.min(high));
        let last = (high / every) as i32;
        let last = if last as f32 * every > high {
            last.saturating_sub(1)
        } else {
            last
        };
        let first = (low / every) as i32;
        let first = if (first as f32 * every) < low {
            first.saturating_add(1)
        } else {
            first
        };
        let known = low <= high;
        let marks = (first..=last).take(if known { MOST } else { 0 });
        marks.map(move |mark| mark as f32 * every)
    }

    /// Whether `value` has such a mark. A tick is not drawn where a longer one stands.
    pub fn has(&self, value: f32) -> bool {
        value % self.every == 0.0
            && self.from.is_none_or(|from| from <= value)
            && self.to.is_none_or(|to| value <= to)
    }
}

/// Why the table of scales cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalesError {
    /// It is no table of scales.
    Table(TableError),
    /// A scale that does not exist, or one in another unit than ours.
    NoScale {
        /// Where.
        line: usize,
    },
    /// A kind of mark that does not exist.
    NoMark {
        /// Where.
        line: usize,
    },
    /// No finite distance above zero.
    NoDistance {
        /// Where.
        line: usize,
    },
    /// Ends that are no numbers, stand the wrong way round, or have no mark themselves, or an upper one that
    /// is not above zero.
    NoEnds {
        /// Where.
        line: usize,
    },
    /// Not by scale, mark and falling distance, or more than one distance for what has one.
    OutOfOrder {
        /// Where.
        line: usize,
    },
}

impl fmt::Display for ScalesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (line, what) = match self {
            Self::Table(error) => return error.fmt(f),
            Self::NoScale { line } => (line, "there is no such scale in this unit"),
            Self::NoMark { line } => (line, "there is no such mark"),
            Self::NoDistance { line } => (line, "this is no distance between marks"),
            Self::NoEnds { line } => (line, "the marks do not begin and end there"),
            Self::OutOfOrder { line } => (
                line,
                "this line belongs before an earlier one or is one too many",
            ),
        };
        write!(f, "line {line}: {what}")
    }
}

impl core::error::Error for ScalesError {}

impl From<TableError> for ScalesError {
    fn from(error: TableError) -> Self {
        Self::Table(error)
    }
}

/// The marks of every scale, scale after scale.
pub fn scales() -> Result<impl Iterator<Item = Result<Marks<'static>, ScalesError>>, ScalesError> {
    read(include_str!("../data/scales.tsv"))
}

fn read(text: &str) -> Result<impl Iterator<Item = Result<Marks<'_>, ScalesError>>, ScalesError> {
    let columns = ["rows", "scale", "unit", "mark", "every", "from", "to"];
    let mut last: Option<Marks<'_>> = None;
    Ok(entries(text, columns)?.map(move |entry| {
        let entry = entry?;
        let line = entry.line;
        let [rows, scale, unit, mark, every, from, to] = entry.cells;
        let mark = Mark::read(mark).ok_or(ScalesError::NoMark { line })?;
        let every = number(every).filter(|every| *every > 0.0);
        let every = every.ok_or(ScalesError::NoDistance { line })?;
        let end = |cell: &str| match cell {
            "-" => Ok(None),
            cell => number(cell)
                .filter(|end| mark == Mark::View || end % every == 0.0)
                .map(Some)
                .ok_or(ScalesError::NoEnds { line }),
        };
        let marks = Marks {
            rows,
            scale: Scale::read(scale, unit).ok_or(ScalesError::NoScale { line })?,
            mark,
            every,
            from: end(from)?,
            to: end(to)?,
        };
        // Some scales are drawn as far below zero as above it, so the upper end has to be above.
        let least = marks.from.unwrap_or(0.0).max(0.0);
        if marks.to.is_some_and(|to| to <= least) {
            return Err(ScalesError::NoEnds { line });
        }
        if last.is_some_and(|last| !follows(&last, &marks)) {
            return Err(ScalesError::OutOfOrder { line });
        }
        last = Some(marks);
        Ok(marks)
    }))
}

fn number(cell: &str) -> Option<f32> {
    cell.parse().ok().filter(|value: &f32| value.is_finite())
}

/// Whether a line may stand right after another. Only short ticks can have two distances.
fn follows(last: &Marks<'_>, next: &Marks<'_>) -> bool {
    let place = |marks: &Marks<'_>| (marks.scale, marks.mark);
    let closer = next.mark == Mark::Minor && next.every < last.every;
    place(last) < place(next) || (place(last) == place(next) && closer)
}

#[cfg(test)]
mod tests;
