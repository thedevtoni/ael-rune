//! The type roles: a font, a size on its line and a weight.

use rune::tok::{Family, TextStyle};

/// The font files, for `AppSpec::fonts`.
pub static FONTS: &[&[u8]] = &[
    include_bytes!("../fonts/Inter.ttf"),
    include_bytes!("../fonts/GeistMono.ttf"),
    include_bytes!("../fonts/GeistSerif.ttf"),
    include_bytes!("../fonts/GeistSans.ttf"),
];

/// The families of the sans and mono slots, for `AppSpec::families`.
pub const FAMILIES: (&str, &str) = ("Inter", "Geist Mono");

const SERIF: Family = Family::Named("Geist Serif");
const TNUM: &str = "'tnum' 1";

const fn sans(size: f32, line: f32, weight: f32) -> TextStyle {
    TextStyle {
        features: TNUM,
        ..TextStyle::new(size, weight).lh(line)
    }
}

/// A page's title, or a large figure.
pub const TITLE: TextStyle = TextStyle {
    features: TNUM,
    ..TextStyle::new(26.0, 500.0).family(SERIF).lh(32.0)
};
/// The title of a dialog or a section.
pub const SUBTITLE: TextStyle = TextStyle {
    features: TNUM,
    ..TextStyle::new(20.0, 500.0).family(SERIF).lh(26.0)
};
/// The interface's text.
pub const BODY: TextStyle = sans(13.0, 20.0, 400.0);
/// `BODY` that stands out.
pub const STRONG: TextStyle = sans(13.0, 20.0, 500.0);
/// Names a control or a figure.
pub const LABEL: TextStyle = sans(12.0, 20.0, 400.0);
/// Heads a group of rows, in sentence case.
pub const CAPS: TextStyle = sans(11.0, 16.0, 600.0).tracking(0.11);
/// A remark under something.
pub const NOTE: TextStyle = sans(11.0, 16.0, 400.0);
/// An identifier, a path or a line of code.
pub const MONO: TextStyle = TextStyle::new(12.0, 400.0).mono().lh(20.0);
