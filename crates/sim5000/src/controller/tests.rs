// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Failure, Kilohertz, Radio, Range, Reading, Transponder};
use avionics_base::transponder::{Code, Mode, Working};
use sim5000_avionics::controller::{Com, Communication, Spacing};
use sim5000_avionics::screens::Display;

use super::*;
use crate::colours::{AMBER, CYAN, GREEN};
use crate::seen::{At, Seen, areas, lines, of, texts};

fn on(khz: f64) -> Reading<Kilohertz> {
    Reading::measured(khz, Range::new(118_000.0, 137_000.0).unwrap())
}

/// As in the figure of the guide.
fn figure() -> Communication {
    Communication {
        radios: [[133_300.0, 121_900.0], [128_200.0, 118_200.0]].map(|[active, standby]| Radio {
            active: on(active),
            standby: on(standby),
            ..Radio::default()
        }),
        microphone: Some(Com::One),
        heard: Some([true, false]),
        tuned: Some(Com::One),
        transponder: Transponder {
            code: Reading::told(Code::VISUAL),
            mode: Reading::told(Mode::Altitude),
            working: Reading::told(Working::Altitude),
            replying: Reading::told(true),
            identifying: Reading::told(false),
            ..Transponder::default()
        },
        ..Communication::UNKNOWN
    }
}

fn seen_on(works_on: Display, communication: Communication) -> Vec<Seen> {
    shown(&Controller {
        communication,
        ..Controller::new(works_on)
    })
}

fn shown(controller: &Controller) -> Vec<Seen> {
    of(&ControllerScreen::new().unwrap().frame(controller).unwrap())
}

fn seen(communication: Communication) -> Vec<Seen> {
    seen_on(Display::MultiFunction, communication)
}

/// The words of this colour in the bar, from left to right and down.
fn words(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let mut all = texts(seen, colour);
    all.retain(|(_, at)| at[1] < 125.0);
    all.sort_by(|(_, a), (_, b)| (a[0], a[1]).partial_cmp(&(b[0], b[1])).unwrap());
    all.into_iter().map(|(text, _)| text).collect()
}

/// The place of a word of any colour.
fn at(seen: &[Seen], word: &str) -> At {
    let mut all = [WHITE, GREEN, CYAN, AMBER]
        .into_iter()
        .flat_map(|colour| texts(seen, colour));
    all.find(|(text, _)| text == word).unwrap().1
}

/// The fields that are crossed out, each with both its lines.
fn crossed(seen: &[Seen]) -> Vec<[At; 2]> {
    let lines = lines(seen, AMBER, 2.0);
    assert_eq!(lines.len() % 2, 0);
    lines
        .chunks(2)
        .map(|pair| [pair[0][0], pair[0][1]])
        .collect()
}

/// [3: SYS-052]
#[test]
fn the_five_zones_follow_each_other_from_edge_to_edge() {
    let mut top = 0.0;
    for zone in Zone::ALL {
        let place = place(zone);
        assert_eq!([place.x, place.y, place.w], [0.0, top, 480.0], "{zone:?}");
        top = place.bottom();
    }
    assert_eq!(top, 640.0);
    let seen = seen(figure());
    assert!((125.0..146.0).contains(&at(&seen, "Home")[1]));
    assert!(at(&seen, "COM1")[1] < 125.0);
    let labels = areas(&seen, LABELS[0]);
    assert_eq!((labels[0][0], labels[0][2]), ([0.0, 605.0], [480.0, 640.0]));
}

/// [3: SYS-059]
#[test]
fn the_end_of_the_bar_follows_the_display_under_control() {
    for display in Display::ALL {
        let seen = seen_on(display, figure());
        let has = |word: &str| texts(&seen, WHITE).iter().any(|(text, _)| text == word);
        let has_transponder = texts(&seen, GREEN).iter().any(|(text, _)| text == "1200");
        assert!(has("COM1") && has("COM2") && has("Intercom"));
        let is_middle = display == Display::MultiFunction;
        assert_eq!((has_transponder, has("Traffic")), (is_middle, !is_middle));
        assert_eq!((has("Home"), has("PFD Home")), (is_middle, !is_middle));
        // Only the transponder has the brown tone.
        let brown = areas(&seen, Rgba8::rgb(50, 43, 43));
        assert_eq!(!brown.is_empty(), is_middle);
        assert!(brown.iter().flatten().all(|at| at[0] > 400.0));
    }
}

/// [3: SYS-060]
#[test]
fn the_bar_has_its_parts_from_the_left_as_in_the_guide() {
    let seen = seen(figure());
    let columns = [
        ["Audio &", "Intercom"],
        ["COM1", "133.30"],
        ["133.30", "STBY"],
        ["STBY", "121.90"],
        ["MIC", "MON"],
        ["COM2", "128.20"],
        ["128.20", "118.20"],
        ["XPDR1", "ALT"],
        ["ALT", "1200"],
    ];
    for [upper, lower] in columns {
        assert!(at(&seen, upper)[1] < at(&seen, lower)[1], "{upper} {lower}");
    }
    let across = ["Audio &", "COM1", "MIC", "COM2", "XPDR1"].map(|word| at(&seen, word)[0]);
    assert!(across.is_sorted());
    assert_eq!(crossed(&seen), [] as [[At; 2]; 0]);
}

#[test]
fn green_is_where_the_crew_talks_and_cyan_what_it_tunes() {
    let seen_one = seen(figure());
    assert_eq!(words(&seen_one, GREEN), ["133.30", "1200"]);
    assert_eq!(words(&seen_one, CYAN), ["121.90", "XPDR1", "ALT"]);
    let seen_two = seen(Communication {
        microphone: Some(Com::Two),
        tuned: Some(Com::Two),
        ..figure()
    });
    assert_eq!(words(&seen_two, GREEN), ["128.20", "1200"]);
    assert!(words(&seen_two, CYAN).contains(&"118.20".to_owned()));
    assert!(!words(&seen_two, CYAN).contains(&"121.90".to_owned()));
}

#[test]
fn the_arrows_point_to_the_radios_that_are_used() {
    let tips = |communication| {
        let mut tips: Vec<_> = areas(&seen(communication), GREEN)
            .into_iter()
            .map(|corners| (corners[1][0] < corners[0][0], corners[1][1]))
            .collect();
        tips.sort_by(|a, b| a.partial_cmp(b).unwrap());
        tips
    };
    assert_eq!(tips(figure()), [(true, 39.0), (true, 81.0)]);
    let both = Communication {
        microphone: Some(Com::Two),
        heard: Some([true, true]),
        ..figure()
    };
    assert_eq!(tips(both), [(false, 39.0), (false, 81.0), (true, 81.0)]);
}

/// A frequency that nobody tells is shown as missing, and no other one takes its place.
#[test]
fn what_nobody_tells_is_crossed_out() {
    let nothing = seen(Communication::UNKNOWN);
    // Two radios, microphone, monitor, mode and code.
    assert_eq!(crossed(&nothing).len(), 6);
    for colour in [WHITE, GREEN, CYAN] {
        let is_number = |(text, _): &(String, At)| text.parse::<f64>().is_ok();
        assert!(!texts(&nothing, colour).iter().any(is_number));
    }
    // The names stay, so it can be read what is missing.
    for word in ["COM1", "COM2", "STBY", "MIC", "MON", "XPDR1"] {
        at(&nothing, word);
    }
}

#[test]
fn one_frequency_that_is_missing_leaves_the_other() {
    let mut told = figure();
    told.radios[0].standby = Reading::no_data();
    let seen = seen(told);
    assert_eq!(words(&seen, GREEN), ["133.30", "1200"]);
    let [[[_, top], [_, foot]]] = crossed(&seen)[..] else {
        panic!("one field");
    };
    assert!(top > 83.8 && foot < 125.0);
}

#[test]
fn a_transponder_that_failed_says_so_and_shows_no_code() {
    let mut told = figure();
    told.transponder.mode = Reading::failed(Failure::Told);
    let seen = seen(told);
    assert_eq!(words(&seen, AMBER), ["XPDR1", "FAIL"]);
    assert_eq!(words(&seen, GREEN), ["133.30"]);
    assert_eq!(crossed(&seen).len(), 1);
}

#[test]
fn a_transponder_in_standby_has_its_code_in_cyan() {
    let mut told = figure();
    told.transponder.mode = Reading::told(Mode::Standby);
    told.transponder.replying = Reading::told(false);
    let seen = seen(told);
    let cyan = words(&seen, CYAN);
    assert!(cyan.contains(&"1200".to_owned()) && cyan.contains(&"STBY".to_owned()));
    assert!(
        !texts(&seen, crate::colours::BLACK)
            .iter()
            .any(|(text, _)| text == "R")
    );
}

/// Every channel stays in its frame, with the narrow spacing too.
#[test]
fn a_frequency_fits_its_room() {
    let mut told = figure();
    told.spacing = Spacing::Narrow;
    let seen = seen(told);
    let faces = Faces::load().unwrap();
    let mut shown = 0;
    for one in &seen {
        if let crate::seen::Shape::Text(text, _, size, _) = &one.shape
            && text.len() == 7
            && text.contains('.')
        {
            let width = faces.width(FaceId::Flight, *size, text).unwrap();
            assert!(width <= 92.1, "{text}: {width}");
            shown += 1;
        }
    }
    assert_eq!(shown, 4);
}

/// The face of the flight instruments draws small letters as small capitals. The guide has real ones.
#[test]
fn words_with_small_letters_have_a_face_that_has_them() {
    use indicate_instrument_scene::{Cmd, SceneCmds};
    let mut worded = Vec::new();
    for works_on in Display::ALL {
        let controller = Controller {
            communication: figure(),
            ..Controller::new(works_on)
        };
        let frame = ControllerScreen::new().unwrap().frame(&controller);
        let mut face = None;
        for command in SceneCmds::new(&frame.unwrap().sheets[0].scenes[0].scene).unwrap() {
            match command.unwrap() {
                Cmd::Font { slot } => face = Some(slot),
                Cmd::Text { text, size, .. } if text.contains(|c: char| c.is_lowercase()) => {
                    assert_eq!(face, Some(FaceId::Regular.slot()), "{text}");
                    // Made smaller by a sixth at most to fit its button.
                    assert!(size >= 9.6, "{text}: {size}");
                    worded.push(text.to_owned());
                }
                _ => {}
            }
        }
    }
    for word in [
        "Audio &", "Radios", "Intercom", "Traffic", "Map", "Home", "PFD Home",
    ] {
        assert!(worded.iter().any(|text| text == word), "{word}");
    }
}

#[test]
fn the_line_round_the_title_is_lightest_in_the_middle() {
    let seen = seen(figure());
    let foot = |x: f32| {
        let line = seen.iter().find_map(|one| match &one.shape {
            crate::seen::Shape::Line(ends, _)
                if ends.iter().all(|at| (at[1] - 146.0).abs() < 0.1)
                    && (ends[0][0].min(ends[1][0])..ends[0][0].max(ends[1][0])).contains(&x) =>
            {
                Some(one.colour.g)
            }
            _ => None,
        });
        line.unwrap()
    };
    // From the figure, to a few steps of 255.
    for (far, green) in [(1.0, 227), (50.0, 178), (80.0, 149), (100.0, 129)] {
        for x in [240.0 - far, 240.0 + far] {
            assert!(foot(x).abs_diff(green) < 8, "{x}: {}", foot(x));
        }
    }
}

/// The colours of neighbouring steps are so near that nobody sees where one ends.
#[test]
fn the_grounds_of_both_bars_are_smooth() {
    let seen = seen(figure());
    for (zone, most) in [(Zone::Communication, 3), (Zone::Buttons, 1)] {
        let zone = place(zone);
        let mut steps: Vec<(f32, Rgba8)> = (seen.iter())
            .filter_map(|one| match &one.shape {
                crate::seen::Shape::Area(at)
                    if at[0][0] == 0.0
                        && at[2][0] == zone.w
                        && at[0][1] >= zone.y
                        && at[2][1] <= zone.bottom() + 0.01 =>
                {
                    Some((at[0][1], one.colour))
                }
                _ => None,
            })
            .collect();
        steps.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(steps.len() > 30);
        for pair in steps.windows(2) {
            let ((y, a), (_, b)) = (pair[0], pair[1]);
            let far = [a.r.abs_diff(b.r), a.g.abs_diff(b.g), a.b.abs_diff(b.b)];
            assert!(far.iter().all(|far| *far <= most), "{y}: {far:?}");
        }
    }
}

/// [3: SYS-329]
#[test]
fn the_bar_says_that_the_transponder_identifies() {
    let mut told = figure();
    assert!(!words(&seen(told), GREEN).contains(&"IDENT".to_owned()));
    told.transponder.identifying = Reading::told(true);
    let seen = seen(told);
    assert_eq!(words(&seen, GREEN), ["133.30", "IDENT", "1200"]);
    let [code, ident] = ["1200", "IDENT"].map(|word| at(&seen, word)[1]);
    assert!(ident < code - 15.0);
}
