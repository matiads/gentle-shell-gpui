//! The rail answers the keyboard: ↑/↓ in the search field move a cursor over
//! the pages it lists, Enter opens the page the cursor points at, and typing
//! drops the cursor so the next ↓ starts from the top of what matches.

use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use super::SettingsView;
use super::navigation::SettingsPage;
use crate::features::workspace::settings_capture_window;

fn draw(cx: &mut VisualTestContext) {
    // The first frame measures the page; the second draws for it.
    for _ in 0..2 {
        cx.run_until_parked();
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
    }
}

/// Configuration open on a wide window, the keyboard in its search field.
fn opened(cx: &mut TestAppContext) -> (Entity<SettingsView>, VisualTestContext) {
    let (settings, mut cx) = settings_capture_window(cx);
    cx.simulate_resize(size(px(1280.), px(900.)));
    draw(&mut cx);
    (settings, cx)
}

fn page(settings: &Entity<SettingsView>, cx: &VisualTestContext) -> SettingsPage {
    settings.read_with(cx, |this, _| this.page)
}

fn cursor(settings: &Entity<SettingsView>, cx: &VisualTestContext) -> Option<SettingsPage> {
    settings.read_with(cx, |this, _| this.nav_cursor)
}

#[gpui::test]
fn arrows_point_at_a_page_and_enter_opens_it(cx: &mut TestAppContext) {
    let (settings, mut cx) = opened(cx);
    let start = page(&settings, &cx);
    assert_eq!(cursor(&settings, &cx), None, "nothing pointed at first");

    // ↓ from nothing points at the first page the rail lists, without opening it.
    cx.simulate_keystrokes("down");
    draw(&mut cx);
    assert_eq!(cursor(&settings, &cx), Some(SettingsPage::ALL[0]));
    assert_eq!(page(&settings, &cx), start, "pointing is not opening");

    // ↑ walks backwards and wraps to the last page.
    cx.simulate_keystrokes("up");
    draw(&mut cx);
    assert_eq!(
        cursor(&settings, &cx),
        Some(SettingsPage::ALL[SettingsPage::ALL.len() - 1]),
        "↑ wraps to the last page"
    );

    // Enter opens the page the cursor points at, and the cursor goes away.
    cx.simulate_keystrokes("enter");
    draw(&mut cx);
    assert_eq!(
        page(&settings, &cx),
        SettingsPage::ALL[SettingsPage::ALL.len() - 1],
        "Enter opens the pointed page"
    );
    assert_eq!(cursor(&settings, &cx), None, "the cursor is spent");
}

#[gpui::test]
fn typing_drops_the_cursor_and_the_arrows_walk_only_what_matches(cx: &mut TestAppContext) {
    let (settings, mut cx) = opened(cx);
    cx.simulate_keystrokes("down");
    draw(&mut cx);
    assert!(
        cursor(&settings, &cx).is_some(),
        "the arrows point somewhere"
    );

    // A query no page matches: typing drops the cursor and the arrows find
    // nothing to point at; Enter opens nothing.
    cx.simulate_input("zzzz");
    draw(&mut cx);
    assert_eq!(cursor(&settings, &cx), None, "typing drops the cursor");
    let before = page(&settings, &cx);
    cx.simulate_keystrokes("down");
    cx.simulate_keystrokes("enter");
    draw(&mut cx);
    assert_eq!(page(&settings, &cx), before, "no match, nothing opened");

    // A query with matches: ↓ points at one of them and Enter opens it.
    cx.update(|window, cx| {
        settings.update(cx, |this, cx| {
            this.settings_search.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
        });
    });
    cx.simulate_input("appearance");
    draw(&mut cx);
    cx.simulate_keystrokes("down");
    draw(&mut cx);
    let pointed = cursor(&settings, &cx).expect("a match is pointed at");
    cx.simulate_keystrokes("enter");
    draw(&mut cx);
    assert_eq!(page(&settings, &cx), pointed, "Enter opens the match");
}

#[gpui::test]
fn tab_leaves_the_search_for_the_controls_of_the_page(cx: &mut TestAppContext) {
    let (settings, mut cx) = opened(cx);
    let query = |settings: &Entity<SettingsView>, cx: &VisualTestContext| {
        settings.read_with(cx, |this, cx| {
            this.settings_search.read(cx).value().to_string()
        })
    };
    cx.simulate_input("th");
    draw(&mut cx);
    assert_eq!(query(&settings, &cx), "th", "typing reaches the search");
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    cx.simulate_input("zz");
    draw(&mut cx);
    assert_eq!(
        query(&settings, &cx),
        "th",
        "after Tab the search no longer takes text"
    );
    cx.update(|window, cx| {
        assert!(window.focused(cx).is_some(), "the keyboard is on a control");
    });
}
