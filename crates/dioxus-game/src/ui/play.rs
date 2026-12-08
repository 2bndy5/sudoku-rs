//! The playing screen: board plus controls, arranged by orientation in CSS.

use super::board::BoardView;
use super::controls::{Controls, control_columns};
use super::{Screen, persist, use_app};
use dioxus::prelude::*;

#[component]
pub fn Play() -> Element {
    let mut app = use_app();
    let n = app.read().game.as_ref().map_or(9, |g| g.max_cells());
    let solved = app.read().screen == Screen::Solved;
    let (pcols, lcols) = control_columns(n);
    let prows = n.div_ceil(pcols);
    let lrows = n.div_ceil(lcols);
    rsx! {
        main {
            class: "play",
            style: "--pcols: {pcols}; --lcols: {lcols}; --prows: {prows}; --lrows: {lrows};",
            button {
                class: "menu-link",
                title: "Menu",
                "aria-label": "Menu",
                onclick: move |_| {
                    let what = app.write().go_home();
                    persist(&app.read(), what);
                },
                "☰"
            }
            BoardView {}
            Controls {}
            if solved {
                SolvedOverlay {}
            }
        }
    }
}

/// Format seconds as `m:ss` (or `h:mm:ss` past an hour).
pub fn format_time(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[component]
fn SolvedOverlay() -> Element {
    let mut app = use_app();
    let (secs, errors) = app
        .read()
        .game
        .as_ref()
        .map_or((0, 0), |g| (g.elapsed_secs, g.errors));
    rsx! {
        div { class: "overlay", role: "dialog", "aria-label": "Solved",
            div { class: "overlay-card",
                h2 { "Solved!" }
                p { "Time: {format_time(secs)}" }
                p { "Errors: {errors}" }
                button {
                    class: "menu-btn primary",
                    onclick: move |_| app.write().screen = Screen::NewGame,
                    "New game"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format_time;

    #[test]
    fn formats_time() {
        assert_eq!(format_time(0), "0:00");
        assert_eq!(format_time(75), "1:15");
        assert_eq!(format_time(3725), "1:02:05");
    }
}
