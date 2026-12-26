// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim5000_avionics::reading::Reading;

use super::*;
use crate::colours::{CYAN, RED};
use crate::flight_display::Instrument;
use crate::seen::{At, Seen, Shape, areas, is, lines, near, seen, seen_on, texts};

fn at(heading: f64) -> Flight {
    Flight {
        heading_deg: is(heading),
        ..Flight::UNKNOWN
    }
}

/// Degrees from the top of the compass to the right, from 0 to 360, and the distance from its middle.
fn place([x, y]: At) -> (f32, f32) {
    let (right, up) = (x - 960.8, 862.5 - y);
    (
        right.atan2(up).to_degrees().rem_euclid(360.0),
        right.hypot(up),
    )
}

/// The angles of the white lines of this width between these distances from the middle, sorted.
fn ticks(seen: &[Seen], width: f32, [from, to]: [f32; 2]) -> Vec<f32> {
    let all = lines(seen, WHITE, width).into_iter();
    let fits =
        all.filter(|[a, b]| (place(*a).1 - from).abs() < 0.1 && (place(*b).1 - to).abs() < 0.1);
    let mut angles: Vec<f32> = fits.map(|[a, _]| place(a).0).collect();
    angles.sort_by(f32::total_cmp);
    angles
}

fn same(angle: f32, other: f32) -> bool {
    let apart = (angle - other).rem_euclid(360.0);
    apart.min(360.0 - apart) < 0.05
}

/// Whether the two lists have the same angles, whichever comes first.
fn all_same(angles: &[f32], wanted: &[f32]) -> bool {
    let has = |all: &[f32], one: f32| all.iter().any(|other| same(*other, one));
    angles.len() == wanted.len() && wanted.iter().all(|one| has(angles, *one))
}

/// [3: PFD-062]
#[test]
fn the_card_has_letters_each_thirty_degrees_and_the_heading_at_its_top() {
    let names = [
        "N", "3", "6", "E", "12", "15", "S", "21", "24", "W", "30", "33",
    ];
    for heading in [0.0, 78.0, 290.4, 360.0] {
        let shown = texts(&seen(&at(heading)), WHITE);
        for (name, value) in names.iter().zip((0..12).map(|one| one as f32 * 30.0)) {
            let mut found = shown.iter().filter(|(text, _)| text == name);
            let angle = (value - heading as f32).to_radians();
            // The place of letters is their left end, up to a letter's width from their middle.
            let middle = polar(CENTRE, 178.0, angle);
            let (_, [x, y]) = found.next().unwrap();
            assert_eq!(found.next(), None);
            assert!(
                (x - middle.x).hypot(y - middle.y) < 20.0,
                "{heading} {name}"
            );
        }
    }
}

/// [3: PFD-063]
#[test]
fn the_card_has_long_ticks_each_ten_degrees_and_short_ones_between_them() {
    for heading in [0.0, 78.0, 290.4] {
        let seen = seen(&at(heading));
        let angles = |first: f32| -> Vec<f32> {
            (0..36)
                .map(|one| one as f32 * 10.0 + first - heading as f32)
                .collect()
        };
        assert!(all_same(&ticks(&seen, 2.4, [194.0, 215.0]), &angles(0.0)));
        assert!(all_same(&ticks(&seen, 2.9, [204.0, 215.0]), &angles(5.0)));
    }
}

/// [3: PFD-064]
#[test]
fn the_heading_stands_above_the_compass_in_three_figures() {
    for (heading, wanted) in [
        (0.0, "360°"),
        (0.4, "360°"),
        (359.6, "360°"),
        (360.0, "360°"),
        (1.0, "001°"),
        (77.6, "078°"),
        (290.0, "290°"),
    ] {
        let shown = texts(&seen(&at(heading)), WHITE);
        let shown = shown.iter().find(|(text, _)| text.ends_with('°'));
        let (text, [x, y]) = shown.unwrap();
        assert_eq!(text, wanted, "{heading}");
        assert!(HEADING.contains(pt(*x, *y)) && HEADING.bottom() < CENTRE.y - RADIUS);
    }
}

/// The middles of the magenta areas with this many corners, as angle and distance.
fn magenta(seen: &[Seen], corners: usize) -> Vec<(f32, f32)> {
    let all = areas(seen, MAGENTA).into_iter();
    let middle = |area: Vec<At>| {
        let sum = area
            .iter()
            .fold([0.0, 0.0], |sum, at| [sum[0] + at[0], sum[1] + at[1]]);
        place(sum.map(|sum| sum / area.len() as f32))
    };
    all.filter(|area| area.len() == corners)
        .map(middle)
        .collect()
}

/// [3: PFD-065]
#[test]
fn a_magenta_diamond_stands_on_the_compass_at_the_track() {
    for (heading, track) in [(0.0, 0.0), (290.0, 300.0), (355.0, 12.0), (10.0, 350.0)] {
        let flight = Flight {
            track_deg: is(track),
            ..at(heading)
        };
        let found = magenta(&seen(&flight), 4);
        let [(angle, out)] = found[..] else {
            panic!("{found:?}")
        };
        assert!(
            same(angle, (track - heading) as f32) && (out - RADIUS).abs() < 5.0,
            "{angle} {out}"
        );
    }
    assert!(magenta(&seen(&at(10.0)), 4).is_empty());
}

/// Requires that the track lies over the scale of the turn and under the white triangle.
fn over_the_scale_and_under_the_triangle(flight: &Flight) {
    let seen = seen(flight);
    let last = |wanted: &dyn Fn(&Seen) -> bool| seen.iter().rposition(wanted).unwrap();
    let ground = last(&|one| matches!(one.shape, Shape::Area(_)) && one.colour == CARD);
    let tick = last(&|one| matches!(one.shape, Shape::Line(_, width) if width == 3.4));
    let area = |one: &Seen, colour: sim_glass::Rgba8, count: usize| {
        one.colour == colour && matches!(&one.shape, Shape::Area(at) if at.len() == count)
    };
    let track = last(&|one| area(one, MAGENTA, 4));
    let foot = |one: &Seen| matches!(&one.shape, Shape::Area(at) if at[1][1] == HEADING.bottom());
    let triangle = last(&|one| area(one, WHITE, 3) && foot(one));
    assert!(ground < track && tick < track && track < triangle);
}

#[test]
fn the_track_lies_over_the_scale_of_the_turn_and_under_the_triangle() {
    for track in [78.0, 87.0, 60.0] {
        over_the_scale_and_under_the_triangle(&Flight {
            track_deg: is(track),
            turn_rate_deg_s: is(1.0),
            ..at(78.0)
        });
    }
}

/// [3: PFD-079]
#[test]
fn above_the_compass_are_ticks_for_half_the_standard_rate_and_for_all_of_it() {
    let flight = Flight {
        turn_rate_deg_s: is(2.0),
        ..at(123.0)
    };
    let seen = seen(&flight);
    // Three degrees a second for six seconds.
    assert!(all_same(&ticks(&seen, 3.4, [219.0, 243.0]), &[-18.0, 18.0]));
    assert!(all_same(&ticks(&seen, 3.4, [219.0, 236.0]), &[-9.0, 9.0]));
}

/// The ends of the magenta arc in degrees from the top, and whether it has an arrowhead.
fn arc(rate: f64) -> (Option<[f32; 2]>, bool) {
    let seen = seen(&Flight {
        turn_rate_deg_s: is(rate),
        ..at(78.0)
    });
    let ends = |one: &Seen| match one.shape {
        Shape::Arc(centre, _, [start, sweep]) if one.colour == MAGENTA => {
            assert!(near(centre, [960.8, 862.5]));
            Some([start, start + sweep])
        }
        _ => None,
    };
    let head = magenta(&seen, 3);
    // It points on in the direction of the turn, its middle a third of the way to its tip.
    let middle = (24.0 + 5.5 / 3.0) * rate.signum() as f32;
    let there = |angle: f32| (angle - middle.rem_euclid(360.0)).abs() < 0.3;
    assert!(head.iter().all(|(angle, _)| there(*angle)), "{head:?}");
    (seen.iter().find_map(ends), !head.is_empty())
}

/// [3: PFD-080]
#[test]
fn a_magenta_arc_goes_from_the_lubber_line_to_the_heading_in_six_seconds() {
    for (rate, wanted) in [(1.5, [0.0, 9.0]), (3.0, [0.0, 18.0]), (-3.0, [-18.0, 0.0])] {
        let (ends, head) = arc(rate);
        let ends = ends.unwrap();
        assert!(
            ends.iter()
                .zip(wanted)
                .all(|(end, wanted)| (end - wanted).abs() < 0.01),
            "{ends:?}"
        );
        assert!(!head);
    }
    assert_eq!(arc(0.0), (None, false));
}

/// [3: PFD-081]
#[test]
fn above_four_degrees_a_second_the_arc_stays_and_has_an_arrowhead() {
    assert!(!arc(4.0).1 && !arc(-4.0).1);
    for rate in [4.1, 9.0] {
        assert_eq!(arc(rate), (arc(4.0).0, true));
        assert_eq!(arc(-rate), (arc(-4.0).0, true));
    }
}

/// The part of PFD-129 without a map. The triangles of the compass with a map come with the map.
#[test]
fn the_marks_around_the_compass_stand_still() {
    for flight in [at(0.0), at(123.0), Flight::UNKNOWN] {
        let marks = ticks(&seen(&flight), 3.4, [220.0, 242.0]);
        assert!(all_same(&marks, &[45.0, 90.0, 135.0, 225.0, 270.0, 315.0]));
    }
}

/// Every tick of the turn rate and every white triangle under the box of the heading.
fn turn_and_lubber(seen: &[Seen]) -> usize {
    let near_nose = |corners: &Vec<At>| place(corners[0]).1 < 200.1 && corners.len() == 3;
    let triangles = areas(seen, WHITE)
        .iter()
        .filter(|one| near_nose(one))
        .count();
    ticks(seen, 3.4, [219.0, 243.0]).len() + ticks(seen, 3.4, [219.0, 236.0]).len() + triangles
}

/// The text `name` in this colour, which has to be there once, and its place.
fn only(seen: &[Seen], colour: Rgba8, name: &str) -> At {
    let all = texts(seen, colour);
    let mut found = all.iter().filter(|(text, _)| text == name);
    let at = found.next().unwrap().1;
    assert_eq!(found.next(), None);
    at
}

/// The other states in which a value is not there.
const MISSING: [Reading<f64>; 2] = [Reading::NO_DATA, Reading::FAILED];

/// [3: PFD-073]
#[test]
fn without_a_heading_the_compass_turns_by_the_track() {
    for heading_deg in MISSING {
        let flight = Flight {
            heading_deg,
            track_deg: is(78.0),
            turn_rate_deg_s: is(3.0),
            ..Flight::UNKNOWN
        };
        let seen = seen(&flight);
        let by_track = |first: f32| {
            (0..36)
                .map(|one| one as f32 * 10.0 + first - 78.0)
                .collect()
        };
        let long: Vec<f32> = by_track(0.0);
        assert!(all_same(&ticks(&seen, 2.4, [194.0, 215.0]), &long));
        let [trk, number] = ["TRK", "078°"].map(|name| only(&seen, MAGENTA, name));
        assert!(HEADING.contains(pt(number[0], number[1])) && trk[0] < HEADING.x);
        assert!(
            !texts(&seen, WHITE)
                .iter()
                .any(|(text, _)| text.ends_with('°'))
        );
        assert!(only(&seen, BLACK, "HDG")[0] > HEADING.right());
        let [(angle, _)] = magenta(&seen, 4)[..] else {
            panic!()
        };
        assert!(same(angle, 0.0));
        assert_eq!(turn_and_lubber(&seen), 0);
        assert!(
            !seen
                .iter()
                .any(|one| matches!(one.shape, Shape::Arc(..)) && one.colour == MAGENTA)
        );
    }
}

/// [3: PFD-075, PFD-144]
#[test]
fn without_heading_and_track_a_red_cross_lies_in_the_box_and_the_card_has_no_letters() {
    for (heading_deg, track_deg) in [(MISSING[0], MISSING[1]), (MISSING[1], MISSING[0])] {
        let flight = Flight {
            heading_deg,
            track_deg,
            turn_rate_deg_s: is(-3.0),
            ..Flight::UNKNOWN
        };
        let seen = seen_on(Instrument::Compass, &flight);
        let inside = |[a, b]: &[At; 2]| [a, b].iter().all(|at| HEADING.contains(pt(at[0], at[1])));
        let cross = lines(&seen, RED, 2.0).into_iter().filter(inside);
        assert_eq!(cross.count(), 2);
        assert!(only(&seen, BLACK, "HDG")[0] > HEADING.right());
        // Nothing can be read: no letter on the card, no figure in the box, no track.
        assert!(texts(&seen, WHITE).is_empty() && texts(&seen, MAGENTA).is_empty());
        assert!(magenta(&seen, 4).is_empty() && magenta(&seen, 3).is_empty());
        assert_eq!(turn_and_lubber(&seen), 0);
        let still: Vec<f32> = (0..36).map(|one| one as f32 * 10.0).collect();
        assert!(all_same(&ticks(&seen, 2.4, [194.0, 215.0]), &still));
        assert_eq!(ticks(&seen, 3.4, [220.0, 242.0]).len(), 6);
    }
}

/// [3: PFD-145]
#[test]
fn without_a_rate_of_turn_there_are_neither_its_arc_nor_its_ticks() {
    for turn_rate_deg_s in MISSING {
        let seen = seen(&Flight {
            turn_rate_deg_s,
            ..at(78.0)
        });
        let arc = |one: &Seen| matches!(one.shape, Shape::Arc(..)) && one.colour == MAGENTA;
        assert!(!seen.iter().any(arc));
        // What is left is the lubber line.
        assert_eq!(turn_and_lubber(&seen), 1);
    }
}

/// [3: PFD-146]
#[test]
fn without_a_track_there_is_no_diamond() {
    for track_deg in MISSING {
        assert!(
            magenta(
                &seen(&Flight {
                    track_deg,
                    ..at(78.0)
                }),
                4
            )
            .is_empty()
        );
    }
}

#[test]
fn the_ground_of_the_scale_of_the_turn_ends_straight() {
    let seen = seen(&Flight {
        turn_rate_deg_s: is(1.0),
        ..at(78.0)
    });
    let round = |one: &Seen| matches!(one.shape, Shape::Arc(..)) && one.colour == CARD;
    assert!(!seen.iter().any(round));
    let grounds = areas(&seen, CARD);
    let [ground] = &grounds[..] else {
        panic!("{}", grounds.len())
    };
    for corner in ground {
        let (angle, out) = place(*corner);
        let aside = angle.min(360.0 - angle);
        assert!(aside < TURN_END + 0.05, "{angle}");
        assert!((out - RADIUS).abs() < 0.1 || (out - TURN_TOP).abs() < 0.1);
    }
    // Both radii at both ends.
    let ends = ground.iter().filter(|corner| {
        let (angle, _) = place(**corner);
        same(angle, TURN_END) || same(angle, -TURN_END)
    });
    assert_eq!(ends.count(), 4);
}

/// [3: PFD-152]
#[test]
fn a_white_aircraft_stands_in_the_middle_with_its_nose_up() {
    let mut shapes = Vec::new();
    let by_track = Flight {
        track_deg: is(200.0),
        ..Flight::UNKNOWN
    };
    for flight in [at(0.0), at(123.0), by_track, Flight::UNKNOWN] {
        // Nothing else that is white and filled lies wholly within forty units of the middle.
        let mut parts = areas(&seen(&flight), WHITE);
        parts.retain(|part| part.iter().all(|corner| place(*corner).1 < 40.0));
        assert!(!parts.is_empty());
        let all: Vec<At> = parts.iter().flatten().copied().collect();
        let reach = |axis: usize, sign: f32| {
            let middle = [960.8, 862.5][axis];
            let out = all.iter().map(|corner| (corner[axis] - middle) * sign);
            out.fold(f32::MIN, f32::max)
        };
        // As wide to the left as to the right, and its widest part, the wings, before its tail.
        assert!((reach(0, 1.0) - reach(0, -1.0)).abs() < 0.1);
        let wide = |corner: &&At| corner[0] - 960.8 > reach(0, 1.0) - 0.1;
        assert!(all.iter().filter(wide).all(|corner| corner[1] < 870.0));
        // The foremost corners are the narrow nose, the hindmost ones the broader tail.
        let half = |down: f32| {
            let at_end = all.iter().filter(|c| (c[1] - 862.5 - down).abs() < 0.1);
            at_end.map(|c| (c[0] - 960.8).abs()).fold(0.0, f32::max)
        };
        assert!(half(-reach(1, -1.0)) < 2.0 && half(reach(1, 1.0)) > 8.0);
        shapes.push(parts);
    }
    // It does not turn.
    assert!(shapes.iter().all(|one| Some(one) == shapes.first()));
}

/// The middle of the cyan bug as angle and distance, if there is one.
fn bug_at(seen: &[Seen]) -> Option<(f32, f32)> {
    let bugs = areas(seen, CYAN);
    let mut bugs = bugs.iter().filter(|area| area.len() == 7);
    let bug = bugs.next()?;
    assert_eq!(bugs.next(), None);
    // Its two inner corners are as far from its middle as each other.
    let [.., right, left] = bug[..] else {
        return None;
    };
    Some(place([
        (right[0] + left[0]) / 2.0,
        (right[1] + left[1]) / 2.0,
    ]))
}

/// [3: PFD-066]
#[test]
fn the_selected_heading_is_a_cyan_bug_and_stands_after_hdg_at_the_upper_left() {
    for (heading, selected, wanted) in [
        (0.0, 360, "360°"),
        (17.0, 16, "016°"),
        (290.0, 78, "078°"),
        (355.0, 5, "005°"),
    ] {
        let flight = Flight {
            selected_heading_deg: Some(selected),
            ..at(heading)
        };
        let seen = seen_on(Instrument::Compass, &flight);
        let (angle, out) = bug_at(&seen).unwrap();
        assert!(same(angle, f32::from(selected) - heading as f32), "{angle}");
        assert!(out < RADIUS && out > RADIUS - 30.0, "{out}");
        let (name, figures) = (only(&seen, WHITE, "HDG"), only(&seen, CYAN, wanted));
        for [x, y] in [name, figures] {
            assert!(SELECTED.contains(pt(x, y)));
        }
        assert!(name[0] < figures[0]);
    }
    assert!(SELECTED.right() < HEADING.x && SELECTED.bottom() < CENTRE.y - 150.0);
}

#[test]
fn the_bug_lies_under_the_triangle_and_under_the_track() {
    let flight = Flight {
        selected_heading_deg: Some(78),
        track_deg: is(78.0),
        ..at(78.0)
    };
    let seen = seen_on(Instrument::Compass, &flight);
    let place = |colour: Rgba8, count: usize| {
        let of = |one: &Seen| matches!(&one.shape, Shape::Area(at) if at.len() == count);
        let last = seen.iter().rposition(|one| one.colour == colour && of(one));
        last.unwrap()
    };
    assert!(place(CYAN, 7) < place(MAGENTA, 4));
    assert!(place(CYAN, 7) < place(WHITE, 3));
}

#[test]
fn without_a_heading_the_bug_goes_by_the_track_and_without_both_only_the_figures_stay() {
    let by_track = Flight {
        selected_heading_deg: Some(100),
        track_deg: is(78.0),
        ..Flight::UNKNOWN
    };
    let (angle, _) = bug_at(&seen_on(Instrument::Compass, &by_track)).unwrap();
    assert!(same(angle, 22.0));
    let neither = Flight {
        track_deg: MISSING[0],
        ..by_track
    };
    let seen = seen_on(Instrument::Compass, &neither);
    assert_eq!(bug_at(&seen), None);
    only(&seen, CYAN, "100°");
}

#[test]
fn a_selected_heading_that_is_not_known_is_not_shown() {
    let seen = seen_on(Instrument::Compass, &at(78.0));
    assert_eq!(bug_at(&seen), None);
    assert!(texts(&seen, CYAN).is_empty());
}
