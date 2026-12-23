//! Home, New game and Generating screens.

use super::{Screen, persist, use_app};
use crate::generate::{
    DIFFICULTIES, NewGameOptions, clamp_difficulty, is_supported, try_generate_game,
};
use crate::platform::next_frame;
use crate::ui::Persist;
use dioxus::prelude::*;
use sudoku_gen::Difficulty;

const SIZES: [u8; 5] = [4, 6, 9, 12, 16];

/// Why the `off` levels are disabled for a board of `size`, or `None` when
/// every level is available.
pub fn levels_hint(size: u8, off: &[Difficulty]) -> Option<String> {
    let names: Vec<&str> = off.iter().map(|d| d.as_str()).collect();
    let list = match names.as_slice() {
        [] => return None,
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let plural = names.len() > 1;
    Some(if size < 9 {
        format!(
            "{list} {} a bigger board.",
            if plural { "need" } else { "needs" }
        )
    } else {
        format!(
            "{list} {} too long on a board this large.",
            if plural { "take" } else { "takes" }
        )
    })
}

/// Smallest comfortable cell size (CSS px) for reading and tapping.
const MIN_CELL_PX: f64 = 28.0;
/// Height of the in-game app bar plus page padding (CSS px), kept in sync with main.css.
const APPBAR_PX: f64 = 48.0;
const PAD_PX: f64 = 12.0;

/// Does a `size`x`size` board fit a `viewport` (width, height in CSS px)
/// with cells of at least [`MIN_CELL_PX`]? An unknown viewport (0x0, e.g.
/// on desktop before it is measured) allows every size.
pub fn size_fits(size: u8, (width, height): (f64, f64)) -> bool {
    if width <= 0.0 || height <= 0.0 {
        return true;
    }
    let available = width.min(height - APPBAR_PX) - 2.0 * PAD_PX;
    f64::from(size) * MIN_CELL_PX <= available
}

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
    let viewport = app.read().viewport;
    let fits = move |size| size_fits(size, viewport);
    let chosen_fits = fits(current.size);
    let some_too_big = SIZES.iter().any(|&s| !fits(s));
    let level_ok = |difficulty: Difficulty| {
        is_supported(NewGameOptions {
            difficulty,
            ..current
        })
    };
    let off: Vec<Difficulty> = DIFFICULTIES.into_iter().filter(|&d| !level_ok(d)).collect();
    let hint = levels_hint(current.size, &off);
    let can_start = chosen_fits && is_supported(current);

    let start = move |_| {
        if can_start {
            app.write().start_generation(opts());
        }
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
                            disabled: !fits(size),
                            onclick: move |_| {
                                let mut o = opts.write();
                                o.size = size;
                                if size > 9 {
                                    o.irregular = false;
                                }
                                *o = clamp_difficulty(*o);
                            },
                            "{size}×{size}"
                        }
                    }
                }
            }
            if some_too_big {
                p { class: "hint", "Larger boards need a bigger screen." }
            }
            label { class: if jigsaw_allowed { "check" } else { "check disabled" },
                input {
                    r#type: "checkbox",
                    checked: current.irregular,
                    disabled: !jigsaw_allowed,
                    onchange: move |e| {
                        let mut o = opts.write();
                        o.irregular = e.checked();
                        *o = clamp_difficulty(*o);
                    },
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
                            disabled: !level_ok(d),
                            onclick: move |_| opts.write().difficulty = d,
                            "{d.as_str()}"
                        }
                    }
                }
            }
            if let Some(hint) = hint {
                p { class: "hint", "{hint}" }
            }
            div { class: "row",
                button { class: "menu-btn", onclick: move |_| app.write().screen = Screen::Home, "Back" }
                button { class: "menu-btn primary", disabled: !can_start, onclick: start, "Start" }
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
        // Yield between attempts so a run of failed jigsaw maps never
        // freezes the page.
        let game = loop {
            if let Some(game) = try_generate_game(opts) {
                break game;
            }
            next_frame().await;
        };
        app.write().finish_generation(game);
        persist(&app.read(), Some(Persist::Save));
    });
    rsx! {
        main { class: "menu",
            p { class: "generating", "Generating…" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_phones_cannot_pick_large_boards() {
        // 320x568 phone (portrait)
        assert!(size_fits(9, (320.0, 568.0)));
        assert!(!size_fits(12, (320.0, 568.0)));
        assert!(!size_fits(16, (320.0, 568.0)));
        // 390x844 phone (portrait)
        assert!(size_fits(12, (390.0, 844.0)));
        assert!(!size_fits(16, (390.0, 844.0)));
        // tablet / desktop
        assert!(size_fits(16, (768.0, 1024.0)));
        assert!(size_fits(16, (1280.0, 800.0)));
    }

    #[test]
    fn unknown_viewport_allows_everything() {
        for size in SIZES {
            assert!(size_fits(size, (0.0, 0.0)));
        }
    }

    #[test]
    fn levels_hint_names_the_disabled_levels() {
        use Difficulty::*;
        assert_eq!(levels_hint(9, &[]), None);
        assert_eq!(
            levels_hint(4, &[Medium, Hard, Expert]).as_deref(),
            Some("Medium, Hard and Expert need a bigger board.")
        );
        assert_eq!(
            levels_hint(16, &[Expert]).as_deref(),
            Some("Expert takes too long on a board this large.")
        );
        assert_eq!(
            levels_hint(16, &[Hard, Expert]).as_deref(),
            Some("Hard and Expert take too long on a board this large.")
        );
    }
}
