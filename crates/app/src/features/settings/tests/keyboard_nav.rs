//! The rail answers the keyboard: ↑/↓ in the search field move a cursor over
//! the pages it lists, Enter opens the page the cursor points at, and typing
//! drops the cursor so the next ↓ starts from the top of what matches.

use std::time::Duration;

use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use super::SettingsView;
use super::navigation::{self, SettingsPage};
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
    cx.update(|window, cx| {
        assert!(window.focused(cx).is_some(), "the keyboard is on a control");
        assert!(
            !settings.read(cx).search_focus(cx).is_focused(window),
            "Tab left the search"
        );
    });
    // Typing on that control still reaches the search, as Tern does.
    cx.simulate_input("zz");
    draw(&mut cx);
    assert_eq!(
        query(&settings, &cx),
        "thzz",
        "typing after Tab goes back to the search"
    );
    cx.update(|window, cx| {
        assert!(
            settings.read(cx).search_focus(cx).is_focused(window),
            "focus returns to the search field"
        );
    });
}

#[gpui::test]
fn page_keys_move_the_cursor_over_the_matches(cx: &mut TestAppContext) {
    let (settings, mut cx) = opened(cx);
    let last = SettingsPage::ALL.len() - 1;

    // Home and End go to the ends of the list.
    cx.simulate_keystrokes("end");
    draw(&mut cx);
    assert_eq!(cursor(&settings, &cx), Some(SettingsPage::ALL[last]));
    cx.simulate_keystrokes("home");
    draw(&mut cx);
    assert_eq!(cursor(&settings, &cx), Some(SettingsPage::ALL[0]));

    // PageDown pages forward ten, clamped at the last page.
    cx.simulate_keystrokes("pagedown");
    draw(&mut cx);
    assert_eq!(cursor(&settings, &cx), Some(SettingsPage::ALL[10]));
    cx.simulate_keystrokes("pageup");
    draw(&mut cx);
    assert_eq!(
        cursor(&settings, &cx),
        Some(SettingsPage::ALL[0]),
        "PageUp clamps at the first page"
    );
    cx.simulate_keystrokes("end pagedown");
    draw(&mut cx);
    assert_eq!(
        cursor(&settings, &cx),
        Some(SettingsPage::ALL[last]),
        "PageDown clamps at the last page"
    );

    // The same keys walk only what the query matches.
    cx.update(|window, cx| {
        settings.update(cx, |this, cx| {
            this.settings_search.update(cx, |state, cx| {
                state.set_value("appearance", window, cx);
            });
        });
    });
    draw(&mut cx);
    let matched = settings.update(&mut cx, |_, cx| navigation::matched_pages("appearance", cx));
    assert!(matched.len() > 2);
    cx.simulate_keystrokes("home");
    draw(&mut cx);
    assert_eq!(cursor(&settings, &cx), matched.first().copied());
    cx.simulate_keystrokes("end");
    draw(&mut cx);
    assert_eq!(cursor(&settings, &cx), matched.last().copied());
    cx.simulate_keystrokes("home pagedown");
    draw(&mut cx);
    assert_eq!(
        cursor(&settings, &cx),
        matched.get(10).or_else(|| matched.last()).copied()
    );
}

#[gpui::test]
fn typing_on_a_switch_goes_to_the_search(cx: &mut TestAppContext) {
    let (settings, mut cx) = opened(cx);
    cx.update(|_, cx| {
        settings.update(cx, |this, cx| {
            this.navigate_to(SettingsPage::NotificationsWater, cx);
        });
    });
    draw(&mut cx);

    // Tab from the search lands on the Water reminder switch.
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    cx.update(|window, cx| {
        assert!(
            !settings.read(cx).search_focus(cx).is_focused(window),
            "Tab left the search for the switch"
        );
        assert!(
            !window
                .context_stack()
                .iter()
                .any(|context| context.contains("Input")),
            "the keyboard is not on a text field"
        );
    });

    cx.simulate_input("theme");
    draw(&mut cx);
    let query = settings.read_with(&cx, |this, cx| {
        this.settings_search.read(cx).value().to_string()
    });
    assert_eq!(query, "theme", "typing on the switch fills the search");
    cx.update(|window, cx| {
        assert!(
            settings.read(cx).search_focus(cx).is_focused(window),
            "focus is back in the search field"
        );
    });
    let matched = settings.update(&mut cx, |_, cx| navigation::matched_pages("theme", cx));
    assert!(matched.contains(&SettingsPage::AppearanceThemes));
    assert!(!matched.contains(&SettingsPage::NotificationsWater));
}

/// The background alpha painted on the flashing row, if any.
fn flash_row_alpha(cx: &mut VisualTestContext) -> Option<f32> {
    let bounds = cx.debug_bounds("settings-row-flash")?;
    let scale = cx.update(|window, _| window.scale_factor());
    let expected = bounds.scale(scale);
    cx.update(|window, _| {
        window
            .painted_quads()
            .into_iter()
            .filter_map(|quad| {
                let color = quad.background.as_solid()?;
                let bounds = quad.bounds;
                let close = |a: f32, b: f32| (a - b).abs() < 0.5;
                (close(bounds.origin.x.0, expected.origin.x.0)
                    && close(bounds.origin.y.0, expected.origin.y.0)
                    && close(bounds.size.width.0, expected.size.width.0)
                    && close(bounds.size.height.0, expected.size.height.0))
                .then_some(color.a)
            })
            .fold(None, |alpha, a| {
                Some(alpha.map_or(a, |current: f32| current.max(a)))
            })
    })
}

#[gpui::test]
fn opening_a_page_from_search_flashes_matching_rows_then_clears(cx: &mut TestAppContext) {
    let (settings, mut cx) = opened(cx);
    // Let the page's entrance animation finish so its opacity no longer masks
    // the flash tint in the painted scene.
    cx.executor().advance_clock(Duration::from_millis(300));
    cx.run_until_parked();
    draw(&mut cx);
    cx.simulate_input("blur");
    draw(&mut cx);
    cx.simulate_keystrokes("down");
    draw(&mut cx);
    assert_eq!(
        cursor(&settings, &cx),
        Some(SettingsPage::AppearanceEffects)
    );
    cx.simulate_keystrokes("enter");
    draw(&mut cx);
    assert_eq!(page(&settings, &cx), SettingsPage::AppearanceEffects);

    let (flash_query, flash_rows) = settings.read_with(&cx, |this, _| {
        (this.flash_query.clone(), this.flash_rows.get())
    });
    assert_eq!(flash_query.as_deref(), Some("blur"));
    assert!(flash_rows >= 1, "the blur row matches");
    assert!(
        cx.debug_bounds("settings-row-flash").is_some(),
        "a matching row is marked"
    );
    let start = flash_row_alpha(&mut cx).expect("the flash tint is painted");
    assert!(
        (start - super::flash::FLASH_ALPHA).abs() < 1e-3,
        "the flash starts at full strength: {start}"
    );

    cx.executor()
        .advance_clock(super::flash::FLASH_DURATION / 2);
    cx.run_until_parked();
    draw(&mut cx);
    let mid = flash_row_alpha(&mut cx).expect("the flash tint is still painted");
    assert!(
        mid < start && mid > 0.0,
        "the tint fades as the animation advances: {start} -> {mid}"
    );

    cx.executor()
        .advance_clock(super::flash::FLASH_DURATION / 2);
    cx.run_until_parked();
    draw(&mut cx);
    let (flash_query, flash_rows) = settings.read_with(&cx, |this, _| {
        (this.flash_query.clone(), this.flash_rows.get())
    });
    assert_eq!(flash_query, None, "the flash clears after its timer");
    assert_eq!(flash_rows, 0);
    assert!(
        cx.debug_bounds("settings-row-flash").is_none(),
        "the flash mark goes with it"
    );
    assert!(
        flash_row_alpha(&mut cx).is_none(),
        "the tint is gone with the flash"
    );
}

#[gpui::test]
fn opening_a_page_from_search_scrolls_to_a_lower_match(cx: &mut TestAppContext) {
    let (settings, mut cx) = opened(cx);
    cx.simulate_input("language");
    draw(&mut cx);
    cx.simulate_keystrokes("down");
    draw(&mut cx);
    cx.simulate_keystrokes("enter");
    draw(&mut cx);
    assert_eq!(page(&settings, &cx), SettingsPage::AppearanceWorkspace);
    assert!(
        cx.debug_bounds("settings-row-flash").is_some(),
        "the language row is marked"
    );
    let offset = cx.update(|_, cx| settings.read(cx).body_offset().y);
    assert!(
        offset < px(0.),
        "the body scrolled to the match: {offset:?}"
    );
}
