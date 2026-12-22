//! The core of the AEL component library for Rune windows: square corners, hairlines, a warm ground
//! and one accent, in light and dark. It follows ael-kit, component by component.
//!
//! A component is a function of the theme and its content that returns its `El`, so handlers and
//! layout go on it as on any element:
//!
//! ```ignore
//! let t = ael_rune::theme(cx.system_dark());
//! button(t, "Save", Variant::Primary).on_press(|s: &mut State| s.save())
//! ```
//!
//! The rules: only the theme's colours; no rounded corners; no blurred shadows; an error is a striped
//! mark (`hazard`) and never red; text takes a type role rather than a size of its own.

#![forbid(unsafe_code)]

mod controls;
pub mod icon;
mod layout;
mod navigation;
mod stats;
mod table;
mod theme;
pub mod typo;

pub use controls::*;
pub use layout::*;
pub use navigation::*;
pub use stats::*;
pub use table::*;
pub use theme::*;
