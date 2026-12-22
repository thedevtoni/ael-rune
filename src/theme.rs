//! The colours: one set for light and one for dark. They are the only ones the components draw with.

use std::sync::LazyLock;

use rune::Color;
use rune::color::oklch;

/// A theme's colours.
#[derive(Clone, Debug)]
pub struct Theme {
    pub dark: bool,
    /// What everything lies on.
    pub ground: Color,
    /// A side panel or a rail, a step from the ground.
    pub panel: Color,
    /// A popup or a card in front of the ground.
    pub raised: Color,
    /// Text, and the outline of what is on or wrong.
    pub ink: Color,
    /// Labels and notes.
    pub secondary: Color,
    /// Placeholders, disabled text and quiet icons. Never body text.
    pub tertiary: Color,
    /// The line of a timeline or a link between nodes.
    pub rail: Color,
    /// Hairlines and the borders of controls.
    pub resting: Color,
    /// The top bar, dark in both themes.
    pub bar: Color,
    /// Text on Bar.
    pub on_bar: Color,
    /// Quiet text on Bar.
    pub on_bar_secondary: Color,
    /// The fill of what is on or chosen: a switch, a primary button.
    pub invert: Color,
    /// Text on Invert.
    pub on_invert: Color,
    /// The keyboard focus and links. It never fills a surface.
    pub accent: Color,
    /// A highlight behind ink.
    pub yellow: Color,
    /// What the pointer is over, or is chosen in a list.
    pub selection: Color,
    /// A data colour.
    pub violet: Color,
    /// A data colour.
    pub blue: Color,
    /// A data colour.
    pub green: Color,
    /// A data colour.
    pub amber: Color,
    /// Violet as a pale fill under ink.
    pub violet_tint: Color,
    /// Blue as a pale fill under ink.
    pub blue_tint: Color,
    /// Green as a pale fill under ink.
    pub green_tint: Color,
    /// Amber as a pale fill under ink.
    pub amber_tint: Color,
    /// The one red: a boundary that must not be crossed. It never means an error, which is a Hazard mark.
    pub forbid: Color,
    /// Forbid as a pale fill.
    pub forbid_tint: Color,
}

static LIGHT: LazyLock<Theme> = LazyLock::new(|| Theme {
    dark: false,
    ground: Color::srgb(0xe9e5e2),
    panel: Color::srgb(0xdedad7),
    raised: Color::srgb(0xf3efec),
    ink: Color::srgb(0x120f0d),
    secondary: Color::srgb(0x55524f),
    tertiary: Color::srgb(0x9b9794),
    rail: Color::srgb(0x74716e),
    resting: Color::srgb(0xc1bdba),
    bar: Color::srgb(0x120f0d),
    on_bar: Color::srgb(0xf3efec),
    on_bar_secondary: Color::srgb(0x9b9794),
    invert: Color::srgb(0x120f0d),
    on_invert: Color::srgb(0xf3efec),
    accent: Color::srgb(0x0c47f3),
    yellow: Color::srgb(0xedff00),
    selection: Color::srgb(0xdde3ff),
    violet: Color::srgb(0x69399d),
    blue: Color::srgb(0x1d4f91),
    green: Color::srgb(0x0e6f56),
    amber: Color::srgb(0x8f5608),
    violet_tint: Color::srgb(0xe9dff5),
    blue_tint: Color::srgb(0xdbe8f8),
    green_tint: Color::srgb(0xd2ece3),
    amber_tint: Color::srgb(0xf2e4cc),
    forbid: oklch(0.5, 0.16, 27.0),
    forbid_tint: oklch(0.915, 0.028, 27.0),
});

static DARK: LazyLock<Theme> = LazyLock::new(|| Theme {
    dark: true,
    ground: Color::srgb(0x1a1815),
    panel: Color::srgb(0x24211f),
    raised: Color::srgb(0x24211f),
    ink: Color::srgb(0xf3efec),
    secondary: Color::srgb(0x9b9794),
    tertiary: Color::srgb(0x74716e),
    rail: Color::srgb(0x74716e),
    resting: Color::srgb(0x383533),
    bar: Color::srgb(0x120f0d),
    on_bar: Color::srgb(0xf3efec),
    on_bar_secondary: Color::srgb(0x9b9794),
    invert: Color::srgb(0xf3efec),
    on_invert: Color::srgb(0x120f0d),
    accent: Color::srgb(0xcedeff),
    yellow: Color::srgb(0xedff00),
    selection: Color::srgb(0x2b2f45),
    violet: Color::srgb(0xc09cf5),
    blue: Color::srgb(0x7cb2f8),
    green: Color::srgb(0x5cd4a6),
    amber: Color::srgb(0xe6b35c),
    violet_tint: Color::srgb(0x332b40),
    blue_tint: Color::srgb(0x283342),
    green_tint: Color::srgb(0x223831),
    amber_tint: Color::srgb(0x3b3122),
    forbid: oklch(0.72, 0.13, 24.0),
    forbid_tint: oklch(0.27, 0.035, 24.0),
});

/// The light theme.
pub fn light() -> &'static Theme {
    &LIGHT
}

/// The dark theme.
pub fn dark() -> &'static Theme {
    &DARK
}

/// The theme for the system's appearance: `theme(cx.system_dark())`.
pub fn theme(dark: bool) -> &'static Theme {
    if dark { &DARK } else { &LIGHT }
}
