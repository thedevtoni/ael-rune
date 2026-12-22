//! Rows of data under quiet headers.

use std::borrow::Cow;
use std::hash::Hash;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, col, row, text};

use crate::{Theme, typo};

type Cell<S> = Rc<dyn Fn(&S, usize) -> El>;

/// A column of a data table.
pub struct Column<S> {
    header: &'static str,
    /// Fixed, or a share of the room left.
    width: Option<f32>,
    end: bool,
    cell: Cell<S>,
}

impl<S> Clone for Column<S> {
    fn clone(&self) -> Self {
        Column {
            header: self.header,
            width: self.width,
            end: self.end,
            cell: self.cell.clone(),
        }
    }
}

impl<S: 'static> Column<S> {
    /// `cell` makes the element of a row, given its index.
    pub fn new(header: &'static str, cell: impl Fn(&S, usize) -> El + 'static) -> Self {
        Column {
            header,
            width: None,
            end: false,
            cell: Rc::new(cell),
        }
    }

    #[must_use]
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }

    /// Sets the column to the end, for numbers.
    #[must_use]
    pub fn end(mut self) -> Self {
        self.end = true;
        self
    }

    fn place(&self, e: El) -> El {
        let e = match self.width {
            Some(w) => e.w(w),
            None => e.grow(1.0).min_w(80.0),
        };
        if self.end { e.justify_end() } else { e }
    }
}

/// The height of a data table's row.
pub const ROW: f32 = 28.0;

/// Rows of data under a header, scrolling in `height`. Only the rows in view are made. `key` tells
/// rows apart; `version` says when they are others, so that the keys are asked for again only then.
/// The rows scroll in the viewport keyed "{label}-scroll".
pub fn data_table<S: 'static>(
    t: &'static Theme,
    label: &str,
    columns: &[Column<S>],
    height: f32,
    rows: usize,
    key: impl for<'a> Fn(&'a S, usize) -> Cow<'a, str> + 'static,
    version: impl Hash,
) -> El {
    let header = row()
        .role("row")
        .w_full()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.resting)
        .border_layout()
        .children(columns.iter().map(|c| {
            c.place(row())
                .role("columnheader")
                .items_center()
                .px(8.0)
                .py(4.0)
                .child(
                    text(c.header)
                        .font(typo::LABEL)
                        .color(t.secondary)
                        .truncate(),
                )
        }));
    let cells: Rc<[Column<S>]> = columns.into();
    let body = col()
        .key(format!("{label}-rows"))
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(rows, ROW, key, move |s: &S, i| {
            row()
                .role("row")
                .row_index(i + 2)
                .w_full()
                .h(ROW)
                .children(cells.iter().map(|c| {
                    c.place(row())
                        .role("cell")
                        .items_center()
                        .px(8.0)
                        .child((c.cell)(s, i))
                }))
        })
        .virtual_rows_version(version);
    col()
        .role("table")
        .label(label)
        .row_count(rows + 1)
        .column_count(columns.len())
        .w_full()
        .h(height)
        .child(header)
        .child(
            col()
                .key(format!("{label}-scroll"))
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(body),
        )
}

/// The text of a plain cell.
pub fn cell_text(t: &Theme, words: impl Into<String>) -> El {
    text(words.into()).font(typo::BODY).color(t.ink).truncate()
}

/// An identifier in a cell.
pub fn cell_mono(t: &Theme, words: impl Into<String>) -> El {
    text(words.into()).font(typo::MONO).color(t.ink).truncate()
}
