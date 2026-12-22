//! The top bar and the sidebar.

use rune::{Current, El, Icon, col, icon, row, text};

use crate::icon as icons;
use crate::{Theme, typo};

/// The bar over an app, 40 high and dark in both themes.
pub fn top_bar(t: &Theme, brand: &str, end: impl IntoIterator<Item = El>) -> El {
    row()
        .role("banner")
        .items_center()
        .w_full()
        .h(40.0)
        .px(16.0)
        .gap(24.0)
        .fill(t.bar)
        .child(
            text(brand)
                .font(typo::STRONG.tracking(0.52))
                .color(t.on_bar)
                .grow(1.0)
                .truncate(),
        )
        .child(row().items_center().gap(20.0).children(end))
}

/// The outcome of a check in one line, on the top bar.
pub fn status_on_bar(t: &Theme, errors: usize, warnings: usize) -> El {
    let r = row().items_center().gap(8.0);
    if errors + warnings == 0 {
        return r
            .gap(6.0)
            .child(icon(&icons::CHECK_CIRCLE, 16.0).color(t.on_bar_secondary))
            .child(text("All rules pass").font(typo::BODY).color(t.on_bar));
    }
    let words = |n: usize, one: &str| {
        if n == 1 {
            format!("1 {one}")
        } else {
            format!("{n} {one}s")
        }
    };
    let mut r = r;
    if errors > 0 {
        r = r.child(
            row()
                .items_center()
                .gap(6.0)
                .child(crate::controls::stripes(t.bar, t.on_bar))
                .child(
                    text(words(errors, "error"))
                        .font(typo::STRONG)
                        .color(t.on_bar),
                ),
        );
    }
    if warnings > 0 {
        r = r.child(
            text(words(warnings, "warning"))
                .font(typo::STRONG)
                .color(t.on_bar)
                .px(6.0)
                .border(1.5, t.on_bar)
                .border_layout(),
        );
    }
    r
}

/// A page of a sidebar.
#[derive(Clone, Debug)]
pub struct SidebarItem {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static Icon,
    /// Goes at the row's end while it is not 0.
    pub count: usize,
}

/// Items of a sidebar under a heading, "" for none.
#[derive(Clone, Debug)]
pub struct SidebarGroup {
    pub label: &'static str,
    pub items: Vec<SidebarItem>,
}

/// An app's main navigation, a column of 240 beside the page.
pub fn sidebar<S: 'static>(
    t: &Theme,
    groups: &[SidebarGroup],
    current: &str,
    pick: impl Fn(&mut S, &'static str) + Clone + 'static,
) -> El {
    let mut nav = col()
        .key("sidebar")
        .role("navigation")
        .label("Main")
        .focus_group()
        .w(240.0)
        .h_full()
        .py(8.0)
        .fill(t.panel)
        .border_sides([0.0, 1.0, 0.0, 0.0], t.resting)
        .border_layout();
    for (i, g) in groups.iter().enumerate() {
        let mut group = col();
        if i > 0 {
            group = group
                .mt(8.0)
                .pt(8.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], t.resting)
                .border_layout();
        }
        if !g.label.is_empty() {
            group = group.role("group").label(g.label).child(
                text(g.label)
                    .font(typo::CAPS)
                    .color(t.secondary)
                    .px(16.0)
                    .pb(4.0),
            );
        }
        for it in &g.items {
            let on = it.id == current;
            let (id, pick) = (it.id, pick.clone());
            let ink = if on { t.on_invert } else { t.ink };
            let mut line = row()
                .key(it.id)
                .role("link")
                .label(it.label)
                .focusable(true)
                .focus_ring(2.0, -2.0, t.accent)
                .items_center()
                .w_full()
                .h(28.0)
                .gap(8.0)
                .pl(16.0)
                .pr(12.0)
                .on_press(move |s: &mut S| pick(s, id))
                .child(icon(it.icon, 16.0).color(ink))
                .child(
                    text(it.label)
                        .font(typo::BODY)
                        .color(ink)
                        .grow(1.0)
                        .truncate(),
                );
            line = if on {
                line.fill(t.invert).current(Current::Page)
            } else {
                line.hover_fill(t.selection)
            };
            if it.count != 0 {
                line = line.child(text(it.count.to_string()).font(typo::NOTE).color(if on {
                    t.on_invert
                } else {
                    t.secondary
                }));
            }
            group = group.child(line);
        }
        nav = nav.child(group);
    }
    nav
}
