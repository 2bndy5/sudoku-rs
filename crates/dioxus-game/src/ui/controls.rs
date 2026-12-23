//! The input group: numbers, Notes, Erase and Undo.

use super::{persist, use_app};
use crate::game::{Input, value_label};
use dioxus::prelude::*;

/// Number-button columns in (portrait, landscape) orientation.
pub fn control_columns(max_cells: u8) -> (u8, u8) {
    match max_cells {
        12 => (6, 3),
        16 => (8, 4),
        n => (n, 3),
    }
}

#[component]
pub fn Controls() -> Element {
    let mut app = use_app();
    let state = app.read();
    let Some(game) = state.game.as_ref() else {
        return rsx! {};
    };
    let n = game.max_cells();
    let selected = game.selected;
    let notes_mode = game.notes_mode;
    let can_undo = !game.history.is_empty() && !game.is_solved();
    let erase_on = selected == Some(Input::Erase);

    rsx! {
        div {
            class: "controls",
            div { class: "numbers", role: "radiogroup", "aria-label": "Numbers",
                for v in 0..n {
                    {
                        let left = game.remaining(v);
                        let label = value_label(v, n);
                        rsx! {
                            button {
                                key: "{v}",
                                class: if selected == Some(Input::Number(v)) { "num active" } else { "num" },
                                "aria-pressed": "{selected == Some(Input::Number(v))}",
                                "aria-label": "{label}, {left} left",
                                disabled: left == 0,
                                onclick: move |_| app.write().select(Input::Number(v)),
                                "{label}"
                                if left > 0 {
                                    span { class: "left", "{left}" }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "actions",
                button {
                    class: if notes_mode { "action notes-toggle active" } else { "action notes-toggle" },
                    "aria-pressed": "{notes_mode}",
                    title: "Notes",
                    onclick: move |_| app.write().toggle_notes(),
                    "✎"
                    span { class: "label", "Notes" }
                }
                button {
                    class: if erase_on { "action erase active" } else { "action erase" },
                    "aria-pressed": "{erase_on}",
                    title: "Erase",
                    onclick: move |_| app.write().select(Input::Erase),
                    "⌫"
                    span { class: "label", "Erase" }
                }
                button {
                    class: "action undo",
                    title: "Undo",
                    disabled: !can_undo,
                    onclick: move |_| {
                        let what = app.write().undo();
                        persist(&app.read(), what);
                    },
                    "↶"
                    span { class: "label", "Undo" }
                }
            }
        }
    }
}
