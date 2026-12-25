// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use crate::read::{file, rows};

/// What the original calls something, and what this deck calls it.
fn words() -> Vec<(String, String)> {
    let text = file("words.tsv");
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(lines.next(), Some("original\tours\tabout"));
    let pair = |line: &str| {
        let cells: Vec<_> = line.split('\t').collect();
        let [original, ours, _] = cells[..] else {
            panic!("{line:?} has not three cells");
        };
        (original.into(), ours.into())
    };
    lines.map(pair).collect()
}

#[test]
fn no_row_has_a_name_that_the_deck_must_not_show() {
    for row in rows() {
        for (original, ours) in words() {
            let there = row.text.contains(&original);
            assert!(!there, "{} says {original}, ours is {ours}", row.id);
        }
    }
}

#[test]
fn a_row_shows_each_name_of_ours() {
    let rows = rows();
    for (original, ours) in words() {
        let shown = rows.iter().any(|row| row.text.contains(&ours));
        assert!(shown, "no row shows {ours} in place of {original}");
    }
}

#[test]
fn a_longer_name_comes_before_one_that_it_contains() {
    let words = words();
    for (at, (first, _)) in words.iter().enumerate() {
        for (later, _) in &words[at + 1..] {
            assert!(!later.contains(first), "{first} stands before {later}");
        }
    }
}
