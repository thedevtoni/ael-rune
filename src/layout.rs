//! Pages, sections, cards and lines.

use rune::{El, col, el, row, text};

use crate::{Theme, typo};

/// The head of a page: its title in serif.
pub fn page_header(t: &Theme, title: &str) -> El {
    text(title)
        .font(typo::TITLE)
        .color(t.ink)
        .role("heading")
        .level(1)
}

/// Content under a quiet heading.
pub fn section(t: &Theme, title: &str, content: impl IntoIterator<Item = El>) -> El {
    col()
        .gap(6.0)
        .child(
            text(title)
                .font(typo::CAPS)
                .color(t.secondary)
                .role("heading")
                .level(3),
        )
        .children(content)
}

/// Content in a hairline frame.
pub fn card(t: &Theme, content: impl IntoIterator<Item = El>) -> El {
    col()
        .padding(12.0)
        .gap(12.0)
        .border(1.0, t.resting)
        .border_layout()
        .children(content)
}

/// A label in a lane of 96, and its value.
pub fn text_row(t: &Theme, label: &str, value: &str) -> El {
    row()
        .role("group")
        .label(label)
        .items_start()
        .w_full()
        .min_h(22.0)
        .py(1.0)
        .child(text(label).font(typo::LABEL).color(t.secondary).w(96.0))
        .child(text(value).font(typo::BODY).color(t.ink).grow(1.0).wrap())
}

/// A hairline as wide as its parent.
pub fn divider(t: &Theme) -> El {
    el().role("separator").w_full().h(1.0).fill(t.resting)
}
