//! The components in Rune's headless runtime, clicked as a user would.

use std::borrow::Cow;

use ael_rune::*;
use rune::{Cx, El, Env, Runtime, TextEdit, col};

#[derive(Default)]
struct State {
    pressed: u32,
    on: bool,
    plan: usize,
    page: &'static str,
    name: TextEdit,
    rows: usize,
}

fn open(state: State, view: fn(&State, &mut Cx<State>) -> El) -> Runtime<State> {
    let mut rt = Runtime::new(
        state,
        view,
        (800.0, 600.0),
        Env {
            system_dark: false,
            scale: 2.0,
        },
    );
    rt.frame(0.0);
    rt
}

fn click(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key}"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

#[test]
fn controls_act() {
    fn view(s: &State, _: &mut Cx<State>) -> El {
        let t = light();
        col()
            .gap(8.0)
            .child(
                button(t, "Save", Variant::Primary)
                    .key("save")
                    .on_press(|s: &mut State| s.pressed += 1),
            )
            .child(
                button(t, "Off", Variant::Outline)
                    .key("off")
                    .on_press(|s: &mut State| s.pressed += 100)
                    .disabled(true),
            )
            .child(
                switch(t, "Live", None, s.on)
                    .key("live")
                    .on_press(|s: &mut State| s.on ^= true),
            )
            .child(segmented(
                t,
                "Plan",
                &["All", "Free", "Team"],
                s.plan,
                |s: &mut State, i| s.plan = i,
            ))
            .child(text_field(t, "Name", None, &s.name, |s: &mut State| {
                &mut s.name
            }))
    }
    let mut rt = open(State::default(), view);
    click(&mut rt, "save");
    click(&mut rt, "off");
    assert_eq!(rt.state.pressed, 1, "a disabled button does nothing");
    click(&mut rt, "live");
    assert!(rt.state.on);
    click(&mut rt, "segment-Plan-2");
    assert_eq!(rt.state.plan, 2);
    assert!(rt.find("field-Name").is_some());
}

#[test]
fn sizes_are_those_of_the_go_library() {
    fn view(_: &State, _: &mut Cx<State>) -> El {
        let t = light();
        col()
            .items_start()
            .child(top_bar(t, "Workbench", []).key("bar"))
            .child(button(t, "Export", Variant::Outline).key("button"))
            .child(icon_button(t, &icon::GEAR, "Settings").key("icon"))
            .child(badge(t, "Team", Tone::Blue).key("badge"))
    }
    let rt = open(State::default(), view);
    let height = |key: &str| {
        let [_, _, _, h] = rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0;
        h
    };
    assert_eq!(
        (
            height("bar"),
            height("button"),
            height("icon"),
            height("badge")
        ),
        (40.0, 26.0, 24.0, 18.0)
    );
}

#[test]
fn sidebar_picks_a_page() {
    fn view(s: &State, _: &mut Cx<State>) -> El {
        let item = |id, label| SidebarItem {
            id,
            label,
            icon: &icon::HOUSE,
            count: 0,
        };
        sidebar(
            light(),
            &[SidebarGroup {
                label: "",
                items: vec![item("home", "Home"), item("orders", "Orders")],
            }],
            s.page,
            |s: &mut State, id| s.page = id,
        )
    }
    let mut rt = open(
        State {
            page: "home",
            ..State::default()
        },
        view,
    );
    click(&mut rt, "orders");
    assert_eq!(rt.state.page, "orders");
}

#[test]
fn a_long_table_makes_only_the_rows_in_view() {
    fn view(s: &State, _: &mut Cx<State>) -> El {
        let t = light();
        let columns = [Column::new("Id", move |_: &State, i| {
            cell_mono(t, i.to_string()).key(format!("cell-{i}"))
        })];
        data_table(
            t,
            "Rows",
            &columns,
            300.0,
            s.rows,
            |_: &State, i| Cow::Owned(format!("r{i}")),
            s.rows,
        )
    }
    let rt = open(
        State {
            rows: 100_000,
            ..State::default()
        },
        view,
    );
    assert!(rt.find("cell-0").is_some());
    assert!(rt.find("cell-99999").is_none());
    let made = rt
        .elements()
        .into_iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("cell-")))
        .count();
    assert!((5..60).contains(&made), "{made} rows made");
}

#[test]
fn the_dark_theme_is_another() {
    assert!(theme(true).dark && !theme(false).dark);
    assert_ne!(
        format!("{:?}", dark().ground),
        format!("{:?}", light().ground)
    );
    assert_eq!(
        format!("{:?}", dark().bar),
        format!("{:?}", light().bar),
        "the bar is dark in both"
    );
}
