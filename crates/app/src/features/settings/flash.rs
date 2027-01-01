//! The search's match flash: when a page is opened from the rail's search,
//! its rows whose label and hint match the query light up with an accent tint
//! that fades out, and the body scrolls the first matching row into view.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::*;

use crate::shared::ui;

pub(super) const FLASH_DURATION: Duration = Duration::from_millis(700);
pub(super) const FLASH_ALPHA: f32 = 0.2;

struct Session {
    query: String,
    row: usize,
    matches: usize,
    scrolled: Rc<Cell<bool>>,
    scroll: ScrollHandle,
}

impl Session {
    fn matches(&self, text: &str) -> bool {
        let text = text.to_lowercase();
        self.query
            .split_whitespace()
            .all(|token| text.contains(&token.to_lowercase()))
    }
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
}

/// The current page build's flash session: rows built through [`decorate_row`]
/// while it lives are matched, tinted and (the first one) scrolled into view.
pub(super) struct Guard;

impl Guard {
    pub(super) fn finish(self) -> Summary {
        SESSION.with(|session| {
            let session = session.borrow_mut().take();
            match session {
                Some(session) => Summary {
                    matches: session.matches,
                },
                None => Summary { matches: 0 },
            }
        })
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        SESSION.with(|session| {
            session.borrow_mut().take();
        });
    }
}

pub(super) struct Summary {
    pub(super) matches: usize,
}

pub(super) fn begin(query: Option<&str>, scroll: ScrollHandle) -> Guard {
    let session = query
        .filter(|query| !query.trim().is_empty())
        .map(|query| Session {
            query: query.to_string(),
            row: 0,
            matches: 0,
            scrolled: Rc::new(Cell::new(false)),
            scroll,
        });
    SESSION.with(|slot| {
        *slot.borrow_mut() = session;
    });
    Guard
}

/// Tint a settings row when it matches the active search flash, fading the
/// tint out over [`FLASH_DURATION`].
pub(super) fn decorate_row(row: Div, title: &str, hint: Option<&str>) -> Div {
    SESSION.with(|slot| {
        let mut borrow = slot.borrow_mut();
        let Some(session) = borrow.as_mut() else {
            return row;
        };
        session.row += 1;
        let row_index = session.row;
        let text = match hint {
            Some(hint) if !hint.is_empty() => format!("{title} {hint}"),
            _ => title.to_string(),
        };
        if !session.matches(&text) {
            return row;
        }
        session.matches += 1;
        let scroll = session.scroll.clone();
        let scrolled = session.scrolled.clone();
        drop(borrow);

        let row = row
            .debug_selector(|| "settings-row-flash".into())
            .on_children_prepainted(move |bounds, _, _| {
                if scrolled.replace(true) {
                    return;
                }
                let Some(top) = bounds.iter().map(|bounds| bounds.top()).min() else {
                    return;
                };
                let body_top = scroll.bounds().top();
                let current = scroll.offset();
                let delta = top - body_top - px(24.);
                let next = (current.y - delta).min(px(0.));
                scroll.set_offset(point(current.x, next));
            });
        let tint = div().absolute().inset_0().with_animation(
            ("settings-flash", row_index),
            Animation::new(FLASH_DURATION).with_easing(ease_out_quint()),
            |el, t| el.bg(ui::accent().opacity(FLASH_ALPHA * (1.0 - t))),
        );
        div().relative().child(tint).child(row)
    })
}
