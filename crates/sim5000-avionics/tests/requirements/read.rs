// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::path::Path;

/// A row, and the option under whose heading it stands.
#[derive(Debug)]
pub struct Row {
    pub id: String,
    pub text: String,
    pub gear: String,
    pub option: Option<String>,
}

/// A file of the requirements.
pub fn file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../requirements");
    std::fs::read_to_string(path.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// Every row. That the table itself is in order is what `rows` checks.
pub fn rows() -> Vec<Row> {
    let (mut options, mut option, mut out) = (false, None, Vec::new());
    for line in file("requirements.md").lines() {
        if let Some(part) = line.strip_prefix("## ") {
            (options, option) = (part == "Options", None);
        } else if let Some(name) = line.strip_prefix("### ").filter(|_| options) {
            option = Some(name.to_lowercase());
        }
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        let [_, id, _, text, gear, _, _, _] = cells[..] else {
            continue;
        };
        if id.contains('-') && !id.starts_with('-') {
            out.push(Row {
                id: id.into(),
                text: text.into(),
                gear: gear.into(),
                option: option.clone(),
            });
        }
    }
    assert!(!out.is_empty());
    out
}
