//! Figures and meters.

use rune::{El, Live, LiveText, col, el, icon, row, text};

use crate::icon as icons;
use crate::{Theme, typo};

/// A figure: a text of this build of the view, or one that changes without building the view again.
#[derive(Clone)]
pub enum Figure {
    Text(String),
    Live(LiveText),
}

impl Figure {
    pub(crate) fn el(&self) -> El {
        match self {
            Figure::Text(s) => text(s.as_str()),
            Figure::Live(l) => text(l.get().to_string()).live_text_reflow(l),
        }
    }
}

impl From<String> for Figure {
    fn from(s: String) -> Self {
        Figure::Text(s)
    }
}

impl From<&LiveText> for Figure {
    fn from(l: &LiveText) -> Self {
        Figure::Live(l.clone())
    }
}

/// A figure with its name, and by how much it moved.
pub fn stat_tile(t: &Theme, label: &str, value: impl Into<Figure>, change: f64) -> El {
    let (arrow, sign) = if change < 0.0 {
        (&icons::ARROW_DOWN, "−")
    } else {
        (&icons::ARROW_UP, "+")
    };
    col()
        .role("group")
        .label(label)
        .px(12.0)
        .py(10.0)
        .child(text(label).font(typo::LABEL).color(t.secondary).truncate())
        .child(
            row()
                .items_baseline()
                .gap(8.0)
                .child(value.into().el().font(typo::TITLE).color(t.ink))
                .child(
                    row()
                        .items_center()
                        .gap(4.0)
                        .child(icon(arrow, 10.0).color(t.ink))
                        .child(
                            text(format!("{sign}{}", change.abs()))
                                .font(typo::LABEL)
                                .color(t.ink)
                                .nowrap(),
                        ),
                ),
        )
}

/// Tiles side by side in one frame with hairlines between.
pub fn stat_row(t: &Theme, tiles: impl IntoIterator<Item = El>) -> El {
    el().w_full().border(1.0, t.resting).border_layout().child(
        el().w_full()
            .auto_fit_columns(150.0)
            .children(tiles.into_iter().enumerate().map(|(i, tile)| {
                // Every tile but the first draws the hairline before it.
                if i == 0 {
                    tile
                } else {
                    tile.border_sides([0.0, 0.0, 0.0, 1.0], t.resting)
                }
            })),
    )
}

/// A share, from 0 to 1, as a bar over a hairline, at most 240 wide.
pub fn meter_bar(t: &Theme, share: f32) -> El {
    meter(t, el().w_frac(share.clamp(0.0, 1.0)))
}

/// A `meter_bar` that follows a value without building the view again.
pub fn live_meter_bar(t: &Theme, share: &Live<f32>) -> El {
    meter(t, el().w_full().origin(0.0, 0.5).live_w_frac(share))
}

fn meter(t: &Theme, bar: El) -> El {
    el().w_full()
        .max_w(240.0)
        .h(3.0)
        .a11y_hidden()
        .child(el().absolute(0.0, 1.0).w_full().h(1.0).fill(t.resting))
        .child(bar.absolute(0.0, 0.0).h(3.0).fill(t.secondary))
}
