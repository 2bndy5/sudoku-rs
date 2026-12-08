//! Home, New game and Generating screens.

use super::{Screen, persist, use_app};
use crate::generate::{NewGameOptions, generate_game};
use crate::platform::next_frame;
use crate::ui::Persist;
use dioxus::prelude::*;
use sudoku_gen::Difficulty;

const SIZES: [u8; 5] = [4, 6, 9, 12, 16];
const DIFFICULTIES: [Difficulty; 4] = [
    Difficulty::Easy,
    Difficulty::Medium,
    Difficulty::Hard,
    Difficulty::Expert,
];

#[component]
pub fn Home() -> Element {
    let mut app = use_app();
    let can_continue = app.read().game.as_ref().is_some_and(|g| !g.is_solved());
    rsx! {
        main { class: "menu",
            h1 { "Sudoku" }
            if can_continue {
                button { class: "menu-btn primary", onclick: move |_| { app.write().resume(); }, "Continue" }
            }
            button {
                class: if can_continue { "menu-btn" } else { "menu-btn primary" },
                onclick: move |_| app.write().screen = Screen::NewGame,
                "New game"
            }
        }
    }
}

#[component]
pub fn NewGameMenu() -> Element {
    let mut app = use_app();
    let mut opts = use_signal(NewGameOptions::default);
    let current = opts();
    let jigsaw_allowed = current.size <= 9;

    let start = move |_| {
        app.write().start_generation(opts());
    };

    rsx! {
        main { class: "menu",
            h1 { "New game" }
            fieldset { class: "choice",
                legend { "Size" }
                div { class: "options",
                    for size in SIZES {
                        button {
                            key: "{size}",
                            class: if current.size == size { "opt active" } else { "opt" },
                            "aria-pressed": "{current.size == size}",
                            onclick: move |_| {
                                let mut o = opts.write();
                                o.size = size;
                                if size > 9 {
                                    o.irregular = false;
                                }
                            },
                            "{size}×{size}"
                        }
                    }
                }
            }
            label { class: if jigsaw_allowed { "check" } else { "check disabled" },
                input {
                    r#type: "checkbox",
                    checked: current.irregular,
                    disabled: !jigsaw_allowed,
                    onchange: move |e| opts.write().irregular = e.checked(),
                }
                "Jigsaw regions"
                if !jigsaw_allowed {
                    span { class: "hint", " (up to 9×9)" }
                }
            }
            fieldset { class: "choice",
                legend { "Difficulty" }
                div { class: "options",
                    for d in DIFFICULTIES {
                        button {
                            key: "{d.as_str()}",
                            class: if current.difficulty == d { "opt active" } else { "opt" },
                            "aria-pressed": "{current.difficulty == d}",
                            onclick: move |_| opts.write().difficulty = d,
                            "{d.as_str()}"
                        }
                    }
                }
            }
            div { class: "row",
                button { class: "menu-btn", onclick: move |_| app.write().screen = Screen::Home, "Back" }
                button { class: "menu-btn primary", onclick: start, "Start" }
            }
        }
    }
}

/// Shown while a puzzle is generated. The work runs in this component's
/// scope, which stays mounted until the game is ready (a task spawned by the
/// "New game" screen would be cancelled when that screen unmounts).
#[component]
pub fn Generating(opts: NewGameOptions) -> Element {
    let mut app = use_app();
    use_future(move || async move {
        // Let the "Generating…" screen paint before the blocking work.
        next_frame().await;
        next_frame().await;
        let game = generate_game(opts);
        app.write().finish_generation(game);
        persist(&app.read(), Some(Persist::Save));
    });
    rsx! {
        main { class: "menu",
            p { class: "generating", "Generating…" }
        }
    }
}
