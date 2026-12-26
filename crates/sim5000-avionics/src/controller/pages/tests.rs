// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use super::*;
use crate::messages::Health;
use crate::reading::State;

const WORKS: Health = Health {
    air: State::Valid,
    attitude: State::Valid,
    receiver_gives: true,
};

/// The messages after units that did as each of these says, one step after the other.
fn told(steps: &[[Health; 2]]) -> Messages {
    let mut messages = Messages::default();
    for units in steps {
        messages.step(units);
    }
    messages
}

/// One message only.
fn one() -> Messages {
    let silent = Health {
        air: State::NoData,
        ..WORKS
    };
    told(&[[silent, WORKS]])
}

/// All ten of them.
fn ten() -> Messages {
    let no_fix = Health {
        receiver_gives: false,
        ..WORKS
    };
    let failed = Health {
        air: State::Failed,
        ..no_fix
    };
    told(&[[no_fix, WORKS], [WORKS, no_fix], [failed; 2]])
}

fn bar(page: Page, messages: &Messages) -> Vec<Button> {
    let mut all = Vec::from(Button::ALL);
    all.retain(|button| page.has(*button, messages));
    all
}

const LIST: Page = Page::Messages { above: 0 };

/// [3: SYS-063, SYS-065]
#[test]
fn a_message_brings_its_button_into_the_bar() {
    let none = Messages::default();
    assert_eq!(bar(Page::Home, &none), []);
    assert_eq!(Page::Home.after(Button::Message, &none), Page::Home);
    assert_eq!(one().list().count(), 1);
    assert_eq!(bar(Page::Home, &one()), [Button::Message]);
    assert_eq!(bar(LIST, &one()), [Button::Back, Button::Message]);
}

/// [3: SYS-057, SYS-066]
#[test]
fn it_opens_the_messages_and_back_leads_home() {
    let list = Page::Home.after(Button::Message, &one());
    assert_eq!(list, LIST);
    for display in Display::ALL {
        assert_eq!(list.title(display), "Notifications");
        assert_eq!(Page::Home.title(display), crate::controller::home(display));
    }
    assert_eq!(list.after(Button::Back, &one()), Page::Home);
}

/// [3: SYS-064, SYS-071, SYS-082]
#[test]
fn a_long_list_is_scrolled_by_pages() {
    let messages = ten();
    assert_eq!(messages.list().count(), 10);
    assert_eq!(bar(LIST, &messages), Button::ALL);
    let mut page = LIST;
    for (button, above) in [
        (Button::Up, 0),
        (Button::Down, 4),
        (Button::Down, 6),
        (Button::Down, 6),
        (Button::Up, 2),
        (Button::Up, 0),
    ] {
        page = page.after(button, &messages);
        assert_eq!(page, Page::Messages { above }, "{button:?}");
    }
    // A touch of its button shows the newest again.
    let page = page.after(Button::Down, &messages);
    assert_eq!(page.after(Button::Message, &messages), LIST);
    // Four have room.
    assert_eq!(LIST.after(Button::Down, &one()), LIST);
}
