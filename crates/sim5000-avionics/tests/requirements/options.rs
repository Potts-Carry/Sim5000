// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use crate::read::rows;

#[test]
fn a_row_needs_the_option_under_which_it_stands() {
    for row in rows() {
        let needs = row.gear.strip_prefix("opt: ").map(str::to_lowercase);
        assert_eq!(needs, row.option, "{}", row.id);
    }
}
