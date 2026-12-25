// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeSet;

use sim5000_avionics::screens::{KEYS, Mode};
use sim5000_avionics::softkeys::{BACK, Device, Kind, Level, Page, Softkey, page, pages, places};

use crate::read::{Row, rows};

const MODES: [(Mode, &str); 2] = [(Mode::Full, "Full Mode"), (Mode::Split, "Split Mode")];

fn row(id: &str) -> Row {
    let row = rows().into_iter().find(|row| row.id == id);
    row.unwrap_or_else(|| panic!("no row {id}"))
}

/// The words in single quotes: before the colon that begins the list, and in the first sentence
/// after it.
fn quoted(text: &str) -> (Vec<&str>, Vec<&str>) {
    let (head, list) = text.split_once(": '").unwrap_or_else(|| panic!("{text}"));
    let list = list.split_once("'. ").map_or(list, |(list, _)| list);
    let inside = |text| str::split(text, '\'').skip(1).step_by(2).collect();
    let from_inside = |text| str::split(text, '\'').step_by(2);
    let words = from_inside(list).filter(|word| *word != ".");
    (inside(head), words.collect())
}

fn labels<'a>(keys: impl Iterator<Item = &'a Softkey>) -> Vec<&'a str> {
    keys.map(|key| key.label).collect()
}

/// The softkeys of a level that are there on every aircraft that has the level.
fn always(page: &Page) -> impl Iterator<Item = &Softkey> {
    page.keys.iter().filter(|key| key.needs.is_none())
}

fn name(mode: Mode) -> &'static str {
    let known = MODES.into_iter().find(|(known, _)| *known == mode);
    known.unwrap_or_else(|| panic!("{mode:?}")).1
}

/// The softkeys that open a level of the mode of `page`, each with the level on which it stands.
fn openers(page: &Page) -> Vec<(&'static Page, &'static Softkey)> {
    let on = pages().filter(|on| on.mode == page.mode);
    let keys = on.flat_map(|on| on.keys.iter().map(move |key| (on, key)));
    keys.filter(|(_, key)| key.kind == Kind::Opens(page.level))
        .collect()
}

fn gear(device: Option<Device>) -> String {
    device.map_or("std".into(), |device| format!("opt: {}", device.name()))
}

/// [3: SYS-025, 028, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223]
/// [3: SYS-225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241]
/// [3: SYS-292, 293, 295, 296]
#[test]
fn a_level_has_the_softkeys_of_its_row_in_their_order() {
    for page in pages() {
        let row = row(page.row);
        let (_, list) = quoted(&row.text);
        assert_eq!(labels(always(page)), list, "{}", row.id);
        assert!(row.text.starts_with(name(page.mode)), "{}", row.id);
        assert_eq!(row.gear, gear(page.needs), "{}", row.id);
    }
}

/// [3: SYS-282, 283, 284, 287, 288, 289, 290, 291, 294]
#[test]
fn a_softkey_that_needs_a_device_stands_where_its_row_says() {
    let mut seen = BTreeSet::new();
    for page in pages() {
        for (at, key) in page.keys.iter().enumerate() {
            let Some(needs) = key.needs else { continue };
            let row = row(needs.row);
            assert_eq!(row.gear, gear(Some(needs.device)), "{}", row.id);
            assert!(row.text.starts_with(name(page.mode)), "{}", row.id);
            let same = |key: &&Softkey| key.needs == Some(needs);
            let (head, list) = quoted(&row.text);
            assert_eq!(labels(page.keys.iter().filter(same)), list, "{}", row.id);
            let [opener, beside] = head[..] else {
                panic!("{}: {head:?}", row.id);
            };
            assert_eq!(openers(page)[0].1.label, opener, "{}", row.id);
            let (before, after) = page.keys.split_at(at);
            let free = |key: &&Softkey| key.needs.is_none();
            let neighbour = if row.text.contains(", after '") {
                before.iter().rfind(free)
            } else {
                assert!(row.text.contains(", before '"), "{}", row.id);
                after.iter().find(free)
            };
            assert_eq!(neighbour.map(|key| key.label), Some(beside), "{}", row.id);
            seen.insert(needs.row);
        }
    }
    assert_eq!(seen.len(), 9);
}

#[test]
fn one_softkey_opens_each_level_below_the_top() {
    for page in pages() {
        let openers = openers(page);
        if page.level == Level::Top {
            assert!(openers.is_empty(), "{page:?}");
            continue;
        }
        let [(on, opener)] = openers[..] else {
            panic!("{} is opened by {openers:?}", page.row);
        };
        let row = row(page.row);
        assert_eq!(quoted(&row.text).0, [opener.label], "{}", row.id);
        let needs = opener.needs.map(|needs| needs.device).or(on.needs);
        assert_eq!(page.needs, needs, "{}", row.id);
    }
}

#[test]
fn a_softkey_opens_a_level_that_its_mode_has() {
    for on in pages() {
        for key in on.keys {
            if let Kind::Opens(level) = key.kind {
                assert!(page(on.mode, level).is_some(), "{key:?}");
            }
        }
        assert_eq!(page(on.mode, on.level), Some(on), "it is there twice");
    }
}

#[test]
fn a_softkey_with_a_choice_has_the_words_of_its_row() {
    for page in pages() {
        for key in page.keys {
            let Kind::Choice { row: id, words } = key.kind else {
                continue;
            };
            let row = row(id);
            let (head, list) = quoted(&row.text);
            assert!(head.contains(&key.label), "{id}: {key:?}");
            assert_eq!(words, list, "{id}");
            let other = MODES.iter().filter(|(mode, _)| *mode != page.mode);
            for (_, name) in other {
                assert!(!row.text.starts_with(name), "{id}: {key:?}");
            }
        }
    }
}

/// A row that says between what a softkey chooses is the row of a choice.
#[test]
fn no_choice_of_the_rows_is_missing() {
    let kinds = pages().flat_map(|page| page.keys).map(|key| key.kind);
    let cited: BTreeSet<_> = kinds
        .filter_map(|kind| match kind {
            Kind::Choice { row, .. } => Some(row.to_owned()),
            _ => None,
        })
        .collect();
    let chooses = |row: &Row| {
        let head = row.text.split_once(": '").map(|(head, _)| head);
        head.is_some_and(|head| head.contains("' chooses "))
    };
    let asked: BTreeSet<_> = rows()
        .into_iter()
        .filter(chooses)
        .map(|row| row.id)
        .collect();
    assert!(asked.contains("SYS-303"));
    assert!(asked.is_subset(&cited), "{asked:?} {cited:?}");
}

#[test]
fn the_softkeys_for_on_and_off_are_those_of_the_row() {
    for (mode, id) in [(Mode::Full, "SYS-224"), (Mode::Split, "SYS-243")] {
        let below = pages().filter(|page| page.mode == mode && page.level != Level::Top);
        let switch = |key: &&Softkey| key.kind == Kind::Switch;
        let have: BTreeSet<_> = below
            .flat_map(|page| labels(always(page).filter(switch)))
            .collect();
        let row = row(id);
        let list: BTreeSet<_> = quoted(&row.text).1.into_iter().collect();
        assert_eq!(have, list, "{id}");
    }
    let needing = pages().flat_map(|page| page.keys);
    for key in needing.filter(|key| key.kind == Kind::Switch) {
        if let Some(needs) = key.needs {
            assert!(row(needs.row).text.contains("on and off"), "{key:?}");
        }
    }
}

#[test]
fn each_mode_has_the_places_of_the_requirement() {
    let text = row("SYS-016").text;
    let count = |mode| places(mode).unwrap_or_else(|| panic!("{mode:?}"));
    let (full, split) = (count(Mode::Full), count(Mode::Split));
    let says = format!("Full Mode has {full} places for softkeys and Split Mode has {split},");
    assert!(text.starts_with(&says), "{says}");
    assert_eq!(u32::try_from(full), Ok(KEYS));
}

/// [3: SYS-287, 288, 289, 290]
#[test]
fn the_softkeys_for_lightning_share_one_place() {
    let mut seen = Vec::new();
    for page in pages() {
        assert!(!page.keys.iter().take(1).any(|key| key.shares), "{page:?}");
        for pair in page.keys.windows(2).filter(|pair| pair[1].shares) {
            for (one, other) in [(pair[0], pair[1]), (pair[1], pair[0])] {
                let text = row(one.needs.unwrap_or_else(|| panic!("{one:?}")).row).text;
                let (_, after) = text.split_once("'. ").unwrap_or_else(|| panic!("{text}"));
                assert!(after.contains("the same place"), "{text}");
                assert!(after.contains(&format!("'{}'", other.label)), "{text}");
            }
            seen.push((page.mode, page.level));
        }
    }
    let map = (Mode::Full, Level::Map);
    assert_eq!(seen, [map, (Mode::Split, Level::MapOverlays)]);
}

/// [3: SYS-305]
#[test]
fn the_level_of_the_map_has_the_places_of_the_row() {
    let map = page(Mode::Full, Level::Map).unwrap_or_else(|| panic!("no map"));
    let text = row("SYS-305").text;
    let own = map.keys.iter().filter(|key| !key.shares);
    let labels = labels(own).into_iter().chain([BACK]);
    let places: Vec<_> = labels.zip(1..).collect();
    for label in ["Satellite Radio Lightning", "METAR", BACK] {
        let found = places.iter().find(|(known, _)| *known == label);
        let (_, place) = found.unwrap_or_else(|| panic!("no {label}"));
        let says = format!("'{label}' at place {place}");
        assert!(text.contains(&says), "{says}");
    }
    assert_eq!(places.len(), map.places() + 1);
}

/// The original has one level that leaves no place for `Back`. No other may join it unnoticed.
#[test]
fn every_level_fits_and_only_one_leaves_no_place_for_back() {
    assert!(row("SYS-024").text.contains(&format!("'{BACK}'")));
    let mut without = Vec::new();
    for page in pages() {
        let places = places(page.mode).unwrap_or_default();
        assert!(page.places() <= places, "{}", page.row);
        if page.level != Level::Top && page.places() == places {
            without.push((page.mode, page.level));
        }
    }
    assert_eq!(without, [(Mode::Split, Level::Radar)]);
}
