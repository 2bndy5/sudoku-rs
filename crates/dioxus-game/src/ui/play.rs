//! The playing screen: board plus controls, arranged by orientation in CSS.

use super::board::BoardView;
use super::controls::{Controls, control_columns};
use super::{Screen, persist, use_app};
use crate::game::Game;
use dioxus::prelude::*;
use sudoku_gen::RegionKind;

#[component]
pub fn Play() -> Element {
    let mut app = use_app();
    let state = app.read();
    let n = state.game.as_ref().map_or(9, |g| g.max_cells());
    let title = state.game.as_ref().map(game_title).unwrap_or_default();
    let solved = state.screen == Screen::Solved;
    drop(state);
    let (pcols, lcols) = control_columns(n);
    let prows = n.div_ceil(pcols);
    let lrows = n.div_ceil(lcols);
    rsx! {
        div { class: "game",
            header { class: "appbar",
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
                span { class: "title", "{title}" }
            }
            main {
                class: "play",
                style: "--pcols: {pcols}; --lcols: {lcols}; --prows: {prows}; --lrows: {lrows};",
                BoardView {}
                Controls {}
            }
            if solved {
                SolvedOverlay {}
            }
        }
    }
}

/// The app bar's description of `game`, e.g. "9×9 · Hard · Jigsaw".
pub fn game_title(game: &Game) -> String {
    let n = game.max_cells();
    let mut title = format!("{n}×{n} · {}", game.difficulty.as_str());
    if matches!(game.kind, RegionKind::Irregular { .. }) {
        title.push_str(" · Jigsaw");
    }
    title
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
    use super::{format_time, game_title};

    #[test]
    fn titles_describe_the_game() {
        use crate::generate::{NewGameOptions, generate_game};
        use sudoku_gen::Difficulty;
        let g = generate_game(NewGameOptions {
            size: 9,
            irregular: true,
            difficulty: Difficulty::Hard,
        });
        assert_eq!(game_title(&g), "9×9 · Hard · Jigsaw");
        let g = generate_game(NewGameOptions {
            size: 4,
            irregular: false,
            difficulty: Difficulty::Easy,
        });
        assert_eq!(game_title(&g), "4×4 · Easy");
    }

    #[test]
    fn formats_time() {
        assert_eq!(format_time(0), "0:00");
        assert_eq!(format_time(75), "1:15");
        assert_eq!(format_time(3725), "1:02:05");
    }
}
