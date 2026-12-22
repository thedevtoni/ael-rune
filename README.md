# ael-rune

Native UI components in Rust for [Rune](https://github.com/anomalyco/rune) windows, in the design of [ael-kit](https://github.com/thedevtoni/ael-kit), a React library: square corners, hairlines, a warm ground and one accent, in light and dark. It is an early version and holds the core components:

| Module | Components |
| --- | --- |
| Controls | `button`, `icon_label_button`, `icon_button`, `badge`, `hazard`, `switch`, `checkbox`, `segmented`, `text_field` |
| Layout | `page_header`, `section`, `card`, `text_row`, `divider` |
| Navigation | `top_bar`, `status_on_bar`, `sidebar` |
| Figures | `stat_tile`, `stat_row`, `meter_bar`, `live_meter_bar` |
| Data | `data_table`, which makes only the rows in view |
| Also | `theme` (light and dark), `typo` (type roles and fonts), `icon` (Phosphor) |

Dialogs, menus, selects, toasts and charts are not there yet. It has been looked at on macOS only.

## Use it

It needs Rust 1.99.1, the version that Rune asks for. Take `rune` at the commit that `ael-rune` pins, or their types will not match:

```toml
[dependencies]
ael-rune = { git = "https://github.com/thedevtoni/ael-rune" }
rune = { git = "https://github.com/anomalyco/rune", rev = "1ece1605f53143834589c5fe3f593c9030640f53" }
```

A component is a function of the theme and its content that returns its `El`, so handlers and layout go on it:

```rust
let t = ael_rune::theme(cx.system_dark());
button(t, "Save", Variant::Primary).on_press(|s: &mut State| s.save())
```

Rune is pre-release and changes every day, so `Cargo.toml` pins one commit. `cargo test` runs the components without a window.

Apache-2.0. See [NOTICE](NOTICE) for where the design, the icons and the fonts come from.
