// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::string::ToString;
use std::vec::Vec;

use super::*;

const HEAD: &str = "rows\tscale\tunit\tmark\tevery\tfrom\tto\n";

fn all(lines: &str) -> Result<Vec<(Mark, f32, Option<f32>)>, ScalesError> {
    let short = |marks: Result<Marks<'_>, ScalesError>| marks.map(|m| (m.mark, m.every, m.from));
    read(&format!("{HEAD}{lines}"))?.map(short).collect()
}

#[test]
fn a_scale_is_its_figures_its_ticks_and_what_is_in_view() {
    let lines = "A\tpitch\tdeg\tlabel\t10\t-90\t90\nA\tpitch\tdeg\tminor\t5\t-\t-\n\
                 A\tpitch\tdeg\tminor\t2.5\t-7.5\t-\nA\tpitch\tdeg\tview\t17\t-7\t10\n";
    let expected = [
        (Mark::Label, 10.0, Some(-90.0)),
        (Mark::Minor, 5.0, None),
        (Mark::Minor, 2.5, Some(-7.5)),
        (Mark::View, 17.0, Some(-7.0)),
    ];
    assert_eq!(all(lines).unwrap(), expected);
}

#[test]
fn a_line_that_cannot_be_drawn_is_refused_by_its_number() {
    let first = "A\taltitude\tft\tmajor\t100\t-\t-\n";
    for (line, error) in [
        (
            "depth\tft\tminor\t20\t-\t-",
            ScalesError::NoScale { line: 3 },
        ),
        (
            "altitude\tkt\tminor\t20\t-\t-",
            ScalesError::NoScale { line: 3 },
        ),
        (
            "altitude\tft\tthin\t20\t-\t-",
            ScalesError::NoMark { line: 3 },
        ),
        (
            "altitude\tft\tminor\t0\t-\t-",
            ScalesError::NoDistance { line: 3 },
        ),
        (
            "altitude\tft\tminor\t-20\t-\t-",
            ScalesError::NoDistance { line: 3 },
        ),
        (
            "altitude\tft\tminor\tinf\t-\t-",
            ScalesError::NoDistance { line: 3 },
        ),
        (
            "altitude\tft\tminor\t20\tlow\t-",
            ScalesError::NoEnds { line: 3 },
        ),
        (
            "altitude\tft\tminor\t20\t10\t-",
            ScalesError::NoEnds { line: 3 },
        ),
        (
            "altitude\tft\tminor\t20\t40\t40",
            ScalesError::NoEnds { line: 3 },
        ),
        (
            "altitude\tft\tminor\t20\t-80\t-40",
            ScalesError::NoEnds { line: 3 },
        ),
        (
            "altitude\tft\tminor\t20\t-40\t0",
            ScalesError::NoEnds { line: 3 },
        ),
        (
            "altitude\tft\tmajor\t50\t-\t-",
            ScalesError::OutOfOrder { line: 3 },
        ),
        (
            "altitude\tft\tlabel\t100\t-\t-",
            ScalesError::OutOfOrder { line: 3 },
        ),
        (
            "airspeed\tkt\tminor\t5\t-\t-",
            ScalesError::OutOfOrder { line: 3 },
        ),
    ] {
        assert_eq!(all(&format!("{first}A\t{line}\n")), Err(error), "{line}");
    }
    let minor = |every: &str| format!("A\taltitude\tft\tminor\t{every}\t-\t-\n");
    let error = Err(ScalesError::OutOfOrder { line: 4 });
    assert_eq!(
        all(&format!("{first}{}{}", minor("20"), minor("20"))),
        error
    );
}

#[test]
fn an_error_says_its_line_and_what_is_wrong() {
    for (error, words) in [
        (
            ScalesError::NoMark { line: 3 },
            "line 3: there is no such mark",
        ),
        (
            ScalesError::from(TableError::NoColumns),
            "no line names the columns",
        ),
        (
            ScalesError::from(TableError::LooseCell { line: 5 }),
            "line 5: a cell is empty or not trimmed",
        ),
    ] {
        assert_eq!(error.to_string(), words);
    }
}

fn marks(every: f32, from: Option<f32>, to: Option<f32>) -> Marks<'static> {
    Marks {
        rows: "A",
        scale: Scale::Altitude,
        mark: Mark::Minor,
        every,
        from,
        to,
    }
}

#[test]
fn the_marks_in_view_are_those_between_its_ends() {
    let view = |marks: Marks<'_>, low, high| marks.between(low, high).collect::<Vec<_>>();
    let open = marks(100.0, None, None);
    assert_eq!(view(open, -150.0, 199.0), [-100.0, 0.0, 100.0]);
    assert_eq!(view(open, 100.0, 300.0), [100.0, 200.0, 300.0]);
    assert_eq!(view(open, 101.0, 199.0), []);
    assert_eq!(view(open, -199.0, -101.0), []);
    let ends = marks(2.5, Some(-5.0), Some(5.0));
    assert_eq!(view(ends, -90.0, -3.0), [-5.0]);
    assert_eq!(view(ends, 4.0, 90.0), [5.0]);
    assert_eq!(view(ends, 6.0, 90.0), []);
}

#[test]
fn no_place_on_a_scale_makes_endless_marks() {
    let every = marks(1.0, None, None);
    assert_eq!(every.between(f32::NAN, f32::NAN).count(), 0);
    assert_eq!(every.between(-1e9, 1e9).count(), MOST);
    assert!(every.between(f32::INFINITY, f32::INFINITY).count() <= 1);
}

#[test]
fn a_value_has_a_mark_only_within_the_ends() {
    let ends = marks(2.5, Some(-5.0), Some(5.0));
    let having = [-7.5, -5.0, -2.0, 0.0, 5.0, 7.5].map(|value| ends.has(value));
    assert_eq!(having, [false, true, false, true, true, false]);
}
