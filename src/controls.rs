//! Buttons, badges, toggles, segments and fields.

use rune::tok::TextStyle;
use rune::{Color, El, Icon, TextEdit, col, el, icon, row, text, text_input};

use crate::icon as icons;
use crate::{Theme, typo};

/// How much a button stands out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    /// A plain action.
    #[default]
    Outline,
    /// The one action a form or a dialog is for.
    Primary,
    /// Bare text, for a toolbar.
    Quiet,
}

/// The focus ring of a control: the accent, 2 wide, one point off.
pub(crate) fn ring(e: El, t: &Theme) -> El {
    e.focusable(true).focus_ring(2.0, 1.0, t.accent)
}

/// A button. Its action goes on it: `.on_press(..)`.
pub fn button(t: &Theme, label: &str, variant: Variant) -> El {
    button_with(t, None, label, variant)
}

/// A button with an icon before its label.
pub fn icon_label_button(t: &Theme, svg: &'static Icon, label: &str, variant: Variant) -> El {
    button_with(t, Some(svg), label, variant)
}

fn button_with(t: &Theme, svg: Option<&'static Icon>, label: &str, variant: Variant) -> El {
    let ink = match variant {
        Variant::Outline => t.ink,
        Variant::Primary => t.on_invert,
        Variant::Quiet => t.secondary,
    };
    let mut b = ring(row(), t)
        .role("button")
        .label(label)
        .center()
        .gap(4.0)
        .press_scale(0.97)
        .hover_group();
    b = match variant {
        Variant::Outline => b
            .min_h(26.0)
            .px(8.0)
            .py(2.0)
            .border(1.0, t.resting)
            .border_layout()
            .hover_fill(t.selection),
        Variant::Primary => b
            .min_h(26.0)
            .px(8.0)
            .py(2.0)
            .border(1.0, t.invert)
            .border_layout()
            .fill(t.invert),
        Variant::Quiet => b.min_h(22.0).px(6.0),
    };
    let quiet = variant == Variant::Quiet;
    if let Some(svg) = svg {
        let i = icon(svg, 14.0).color(ink).a11y_hidden();
        b = b.child(if quiet { i.group_color(t.ink) } else { i });
    }
    let words = text(label).font(typo::LABEL).color(ink).nowrap();
    b.child(if quiet {
        words.group_color(t.ink)
    } else {
        words
    })
}

/// An icon that acts, 24 square. The label is its name and its tooltip.
pub fn icon_button(t: &Theme, svg: &'static Icon, label: &str) -> El {
    ring(row(), t)
        .role("button")
        .label(label)
        .help(label)
        .size(24.0, 24.0)
        .center()
        .press_scale(0.97)
        .hover_group()
        .child(icon(svg, 14.0).color(t.secondary).group_color(t.ink))
}

/// The fill of a badge. A tint tells kinds apart; it does not say good or bad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// A hairline and no fill.
    #[default]
    Plain,
    Violet,
    Blue,
    Green,
    Amber,
}

/// A word or two about the thing beside it: a plan, a region, a state.
pub fn badge(t: &Theme, words: &str, tone: Tone) -> El {
    let fill = match tone {
        Tone::Plain => None,
        Tone::Violet => Some(t.violet_tint),
        Tone::Blue => Some(t.blue_tint),
        Tone::Green => Some(t.green_tint),
        Tone::Amber => Some(t.amber_tint),
    };
    let b = row()
        .items_center()
        .w_fit()
        .max_w_full()
        .px(5.0)
        .border(1.0, fill.unwrap_or(t.resting))
        .border_layout();
    let b = match fill {
        Some(c) => b.fill(c),
        None => b,
    };
    b.child(text(words).font(typo::NOTE).color(t.ink).truncate())
}

/// The mark of an error: a small striped square, set before the words that say what is wrong.
pub fn hazard(t: &Theme) -> El {
    stripes(t.ground, t.ink)
}

pub(crate) fn stripes(ground: Color, ink: Color) -> El {
    // The diagonal of a square of 12 is 16.97 long: stripes of 4 along it.
    let at = |points: f32| points / 16.97;
    let mut stops = Vec::with_capacity(10);
    for i in 0..5 {
        let c = if i % 2 == 0 { ink } else { ground };
        stops.push((at(4.0 * i as f32), c));
        stops.push((at(4.0 * (i + 1) as f32).min(1.0), c));
    }
    el().size(12.0, 12.0)
        .linear_gradient(3.0 * std::f32::consts::FRAC_PI_4, stops)
        .a11y_hidden()
}

fn toggle_line(
    t: &Theme,
    role: &'static str,
    label: &str,
    note: Option<&str>,
    on: bool,
    mark: El,
) -> El {
    let mut words = col()
        .shrink()
        .child(text(label).font(typo::BODY).color(t.ink));
    let mut line = row()
        .role(role)
        .label(label)
        .checked(on)
        .focusable(true)
        .items_start()
        .gap(8.0)
        .w_fit()
        .max_w_full();
    if let Some(note) = note {
        words = words.child(text(note).font(typo::NOTE).color(t.secondary).wrap());
        line = line.description(note);
    }
    line.child(mark.mt(3.0).focus_ring(2.0, 0.0, t.accent))
        .child(words)
}

/// A setting that applies at once, on or off. Turn it with `.on_press(..)`.
pub fn switch(t: &Theme, label: &str, note: Option<&str>, on: bool) -> El {
    let thumb = el()
        .size(7.0, 7.0)
        .absolute(if on { 14.0 } else { 2.0 }, 2.0)
        .fill(if on { t.on_invert } else { t.ink });
    let mark = el()
        .size(26.0, 14.0)
        .border(1.5, t.ink)
        .border_layout()
        .fill(if on { t.invert } else { t.ground })
        .child(thumb);
    toggle_line(t, "switch", label, note, on, mark)
}

/// A yes or no, with its label. Turn it with `.on_press(..)`.
pub fn checkbox(t: &Theme, label: &str, note: Option<&str>, on: bool) -> El {
    let mut mark = row()
        .center()
        .size(14.0, 14.0)
        .border(1.5, t.ink)
        .border_layout();
    if on {
        mark = mark
            .fill(t.invert)
            .child(icon(&icons::CHECK_BOLD, 10.0).color(t.on_invert));
    }
    toggle_line(t, "checkbox", label, note, on, mark)
}

/// Chooses exactly one of a few segments, boxed together in a hairline.
pub fn segmented<S: 'static>(
    t: &Theme,
    label: &str,
    segments: &[&str],
    at: usize,
    pick: impl Fn(&mut S, usize) + Clone + 'static,
) -> El {
    row()
        .role("radiogroup")
        .label(label)
        .focus_group()
        .items_center()
        .w_fit()
        .gap(1.0)
        .padding(1.0)
        .border(1.0, t.resting)
        .border_layout()
        .children(segments.iter().enumerate().map(|(i, words)| {
            let on = i == at;
            let pick = pick.clone();
            let s = row()
                .key(format!("segment-{label}-{i}"))
                .role("radio")
                .label(*words)
                .checked(on)
                .focusable(true)
                .focus_ring(2.0, -2.0, t.accent)
                .center()
                .h(22.0)
                .px(6.0)
                .hover_group()
                .on_press(move |s: &mut S| pick(s, i));
            let words = text(*words).font(typo::LABEL).nowrap();
            if on {
                s.fill(t.invert).child(words.color(t.on_invert))
            } else {
                s.child(words.color(t.secondary).group_color(t.ink))
            }
        }))
}

/// A line of text with its label. `edit` finds the text in the state.
pub fn text_field<S: 'static>(
    t: &Theme,
    label: &str,
    hint: Option<&str>,
    value: &TextEdit,
    edit: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
) -> El {
    let style: TextStyle = typo::BODY;
    let input = text_input(value, style)
        .key(format!("field-{label}"))
        .label(label)
        .single_line()
        .color(t.ink)
        .caret_color(t.ink)
        .selection_color(t.selection)
        .w_full()
        .h(28.0)
        .px(8.0)
        .py(3.0)
        .border(1.0, t.resting)
        .border_layout()
        .fill(t.ground)
        .hover_border(t.tertiary)
        .focus_within_ring(2.0, 0.0, t.accent)
        .on_edit(edit);
    let mut f = col()
        .gap(4.0)
        .child(text(label).font(typo::LABEL).color(t.secondary))
        .child(input);
    if let Some(hint) = hint {
        f = f.child(text(hint).font(typo::NOTE).color(t.secondary).wrap());
    }
    f
}
