// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::cell::RefCell;

use sim5000_avionics::scales::{Mark, Marks, Scale, scales};

use crate::read::rows;

/// The table, and which of its lines a sentence has used.
struct Book(Vec<Marks<'static>>, RefCell<Vec<bool>>);

impl Book {
    fn open() -> Self {
        let all = scales().and_then(Iterator::collect::<Result<Vec<_>, _>>);
        let all = all.unwrap_or_else(|error| panic!("scales.tsv: {error}"));
        let used = RefCell::new(vec![false; all.len()]);
        Self(all, used)
    }

    /// The marks of this kind, with the widest distance first.
    fn all(&self, row: &str, scale: Scale, mark: Mark) -> Vec<Marks<'static>> {
        let mut out = Vec::new();
        for (at, marks) in self.0.iter().enumerate() {
            if (marks.scale, marks.mark) == (scale, mark) && marks.rows.split(' ').any(|r| r == row)
            {
                self.1.borrow_mut()[at] = true;
                out.push(*marks);
            }
        }
        out
    }

    /// The only marks of this kind.
    fn one(&self, row: &str, scale: Scale, mark: Mark) -> Marks<'static> {
        let all = self.all(row, scale, mark);
        let [one] = all[..] else {
            panic!("{row}: {scale:?} {mark:?}: {all:?}");
        };
        one
    }

    /// The figures, which have a long tick each.
    fn labels(&self, row: &str, scale: Scale) -> Marks<'static> {
        let [label, major] = [Mark::Label, Mark::Major].map(|mark| self.one(row, scale, mark));
        assert_eq!(
            (label.every, label.from, label.to),
            (major.every, major.from, major.to),
            "{row}"
        );
        label
    }
}

fn text(id: &str) -> String {
    let row = rows().into_iter().find(|row| row.id == id);
    row.unwrap_or_else(|| panic!("no row {id}")).text
}

/// The end of a scale that goes as far below zero as above.
fn end(marks: &Marks<'_>) -> f32 {
    let to = marks.to.unwrap_or_else(|| panic!("{marks:?}"));
    assert_eq!(marks.from, Some(-to), "{marks:?}");
    to
}

/// The values above zero that have such a mark, up to its end.
fn values(marks: &Marks<'_>) -> Vec<f32> {
    let to = end(marks);
    (1..)
        .map(|n| marks.every * n as f32)
        .take_while(|value| *value <= to)
        .collect()
}

/// `10° and 20°`, `1, 2 and 3`.
fn joined(values: &[f32], unit: &str) -> String {
    let each: Vec<_> = values
        .iter()
        .map(|value| format!("{value}{unit}"))
        .collect();
    let (last, before) = each.split_last().unwrap_or_else(|| panic!("no values"));
    format!("{} and {last}", before.join(", "))
}

/// What the requirements say if the table is right, each beside the one that has to say it.
fn tapes(book: &Book) -> Vec<(&'static str, String)> {
    let speed = book.labels("PFD-012", Scale::Airspeed);
    let view = book.one("PFD-013", Scale::Airspeed, Mark::View);
    for mark in [Mark::Label, Mark::Major] {
        let marks = book.one("PFD-013", Scale::Airspeed, mark);
        assert_eq!(marks.from, view.from);
    }
    let from = view.from.unwrap_or_else(|| panic!("{view:?}"));
    let altitude = book.labels("PFD-037", Scale::Altitude);
    let minor = book.one("PFD-037", Scale::Altitude, Mark::Minor);
    let feet = book.one("PFD-038", Scale::Altitude, Mark::View);
    let ticks = "Tape: labels and major ticks every";
    vec![
        ("PFD-012", format!("{ticks} {} kt.", speed.every)),
        (
            "PFD-013",
            format!(
                "the scale starts at {from} kt; {} kt of it are in view.",
                view.every
            ),
        ),
        (
            "PFD-037",
            format!(
                "{ticks} {} ft, and a minor tick every {} ft.",
                altitude.every, minor.every
            ),
        ),
        (
            "PFD-038",
            format!("{} ft of the scale are in view", feet.every),
        ),
    ]
}

fn vertical_speed(book: &Book) -> Vec<(&'static str, String)> {
    let labels = book.labels("PFD-059", Scale::VerticalSpeed);
    let minor = book.one("PFD-059", Scale::VerticalSpeed, Mark::Minor);
    assert_eq!((minor.from, minor.to), (labels.from, labels.to));
    let values = values(&labels);
    let printed: Vec<_> = values.iter().map(|v| format!("'{}'", v / 1000.0)).collect();
    let long = format!("labels and long ticks at {} fpm", joined(&values, ""));
    vec![
        (
            "PFD-059",
            format!(
                "{long} up and down and minor ticks every {} fpm.",
                minor.every
            ),
        ),
        (
            "PFD-059",
            format!("in thousands without a sign ({})", printed.join(", ")),
        ),
        (
            "PFD-061",
            format!(
                "more than {} fpm leaves the pointer at the end",
                end(&labels)
            ),
        ),
    ]
}

fn angles(book: &Book) -> Vec<(&'static str, String)> {
    let pitch = book.labels("PFD-006", Scale::Pitch);
    assert_eq!((pitch.from, pitch.to), (None, None));
    let minor = book.one("PFD-007", Scale::Pitch, Mark::Minor);
    let to = end(&minor);
    let short = format!(
        "a minor mark every {}° from {to}° below to {to}° above",
        minor.every
    );

    let major = values(&book.one("PFD-008", Scale::Roll, Mark::Major));
    let minor = book.all("PFD-008", Scale::Roll, Mark::Minor);
    let mut minor: Vec<_> = minor.iter().flat_map(values).collect();
    minor.sort_by(f32::total_cmp);
    let (major, minor) = (joined(&major, "°"), joined(&minor, "°"));

    let label = book.one("PFD-062", Scale::Compass, Mark::Label).every;
    let [long, little] =
        [Mark::Major, Mark::Minor].map(|mark| book.one("PFD-063", Scale::Compass, mark).every);
    let turn = values(&book.one("PFD-079", Scale::Turn, Mark::Major));
    let [half, standard] = turn[..] else {
        panic!("{turn:?}");
    };
    vec![
        (
            "PFD-006",
            format!(
                "a major mark every {}°, with its figure at both ends",
                pitch.every
            ),
        ),
        ("PFD-007", short),
        (
            "PFD-008",
            format!("Each side has major marks at {major} and minor marks at {minor}."),
        ),
        (
            "PFD-062",
            format!(
                "labels every {label}°, in tens ('{}' for {label}°)",
                label / 10.0
            ),
        ),
        (
            "PFD-063",
            format!("major ticks every {long}°, minor ticks every {little}°."),
        ),
        (
            "PFD-079",
            format!("half the standard rate ({half}°) and for the standard rate ({standard}°)"),
        ),
    ]
}

/// The marks around the compass, without and with the map in it.
fn edges(book: &Book) -> Vec<(&'static str, String)> {
    let [bare, map] = [Scale::CompassEdge, Scale::MapCompassEdge]
        .map(|scale| joined(&values(&book.one("PFD-129", scale, Mark::Major)), "°"));
    vec![
        (
            "PFD-129",
            format!("white marks that stand still, {bare} to each side of the top."),
        ),
        (
            "PFD-129",
            format!("With 'HSI Map' they are white triangles, {map} to each side."),
        ),
    ]
}

#[test]
fn the_requirements_say_the_sentences_that_the_table_gives() {
    let book = Book::open();
    let sentences = [
        tapes(&book),
        vertical_speed(&book),
        angles(&book),
        edges(&book),
    ];
    for (row, sentence) in sentences.into_iter().flatten() {
        let text = text(row);
        assert!(
            text.contains(&sentence),
            "{row}: no {sentence:?} in {text:?}"
        );
    }
    let used = book.1.borrow();
    let all = book.0.iter().zip(used.iter());
    let left: Vec<_> = all.filter(|(_, used)| !**used).collect();
    assert!(left.is_empty(), "{left:#?}");
}

/// What the requirements put at zero of a scale that goes below it and has no mark there.
#[test]
fn a_scale_with_both_signs_has_something_else_at_zero() {
    let book = Book::open();
    let below = |marks: &&Marks<'_>| marks.from.is_some_and(|from| from < 0.0);
    let mut both: Vec<_> = book
        .0
        .iter()
        .filter(below)
        .map(|marks| marks.scale)
        .collect();
    both.dedup();
    let instead = [
        (Scale::VerticalSpeed, "PFD-059", "Zero has no mark"),
        (Scale::Pitch, "PFD-005", "It is the zero of the pitch scale"),
        (
            Scale::Roll,
            "PFD-008",
            "white triangle that points down at zero",
        ),
        (Scale::Turn, "PFD-079", "left and right of the lubber line"),
        (Scale::CompassEdge, "PFD-129", "to each side of the top"),
        (Scale::MapCompassEdge, "PFD-129", "to each side."),
    ];
    assert_eq!(both, instead.map(|(scale, _, _)| scale));
    for (_, row, words) in instead {
        let text = text(row);
        assert!(text.contains(words), "{row}: no {words:?} in {text:?}");
    }
}

#[test]
fn figures_below_zero_have_no_sign() {
    for (row, words) in [
        ("PFD-006", "The figures below the horizon have no sign"),
        ("PFD-059", "The labels are in thousands without a sign"),
    ] {
        let text = text(row);
        assert!(text.contains(words), "{row}: no {words:?} in {text:?}");
    }
}
