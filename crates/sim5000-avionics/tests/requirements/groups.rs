// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeSet;

use crate::read::{file, rows};

/// The head names each group of ids as `SYS system, displays`, with a semicolon between.
#[test]
fn the_head_names_the_groups_of_the_rows() {
    let head = file("requirements.md");
    let about = "- `id`: a group and a number, never used again for something else. ";
    let line = head.lines().find_map(|line| line.strip_prefix(about));
    let line = line.unwrap_or_else(|| panic!("the head does not say what `id` is"));
    let named: BTreeSet<_> = line
        .split("; ")
        .filter_map(|group| group.split_once(' '))
        .map(|(group, _)| group.to_owned())
        .collect();
    let used: BTreeSet<_> = rows()
        .iter()
        .filter_map(|row| row.id.split_once('-'))
        .map(|(group, _)| group.to_owned())
        .collect();
    assert_eq!(named, used);
}

/// The head speaks of rows by their id, and an id that is not there would mislead.
#[test]
fn the_head_cites_rows_that_exist() {
    let text = file("requirements.md");
    let (head, _) = text.split_once("\n## Standard\n").unwrap_or_default();
    let ids: BTreeSet<_> = rows().into_iter().map(|row| row.id).collect();
    let words = head.split(|sign: char| !sign.is_ascii_alphanumeric() && sign != '-');
    let number = |word: &&str| {
        let parts = word.split_once('-');
        parts.is_some_and(|(group, number)| {
            group.len() == 3
                && group.chars().all(|sign| sign.is_ascii_uppercase())
                && number.len() == 3
                && number.chars().all(|sign| sign.is_ascii_digit())
        })
    };
    let cited: Vec<_> = words.filter(number).collect();
    assert!(!cited.is_empty());
    for id in cited {
        assert!(ids.contains(id), "the head speaks of {id}");
    }
}
