//! The Sudoku board.

use super::{persist, use_app};
use crate::edges::cell_edges;
use crate::game::value_label;
use dioxus::prelude::*;
use sudoku_gen::Coord;

/// Columns of the mini grid that shows a cell's notes.
pub fn notes_columns(max_cells: u8) -> u8 {
    match max_cells {
        4 => 2,
        6 | 9 => 3,
        _ => 4,
    }
}

#[component]
pub fn BoardView() -> Element {
    let app = use_app();
    let state = app.read();
    let Some(game) = state.game.as_ref() else {
        return rsx! {};
    };
    let n = game.max_cells();
    let note_cols = notes_columns(n);
    let label = |v: u8| value_label(v, n);
    let highlighted = game.highlighted();

    let cells = (0..n as usize).flat_map(|row| (0..n as usize).map(move |col| Coord { row, col }));
    rsx! {
        div {
            class: "board",
            role: "grid",
            style: "--n: {n}; --note-cols: {note_cols};",
            for coord in cells {
                {
                    let cell = game.cells[coord.row][coord.col];
                    let edges = cell_edges(game, coord);
                    let hue = game.region_hues.get(game.region_of(coord) as usize).copied().unwrap_or(0);
                    let shake = state.shake.filter(|(c, _)| *c == coord).map(|(_, n)| n);
                    let mut class = String::from("cell");
                    for (on, name) in [
                        (cell.given, " given"),
                        (cell.wrong, " wrong"),
                        (shake.is_some(), " shake"),
                        (edges.top, " edge-t"),
                        (edges.right, " edge-r"),
                        (edges.bottom, " edge-b"),
                        (edges.left, " edge-l"),
                    ] {
                        if on {
                            class.push_str(name);
                        }
                    }
                    let key = format!("{}-{}-{}", coord.row, coord.col, shake.unwrap_or(0));
                    rsx! {
                        button {
                            key: "{key}",
                            class: "{class}",
                            style: "--hue: {hue};",
                            "data-row": "{coord.row}",
                            "data-col": "{coord.col}",
                            onclick: move |_| {
                                let mut app = app;
                                let what = app.write().tap(coord);
                                persist(&app.read(), what);
                            },
                            if let Some(v) = cell.value {
                                span {
                                    class: if highlighted == Some(v) { "value match" } else { "value" },
                                    "{label(v)}"
                                }
                            } else if !cell.notes.is_empty() {
                                div { class: "notes",
                                    for v in 0..n {
                                        span {
                                            class: if highlighted == Some(v) && cell.notes.contains(v) { "match" },
                                            if cell.notes.contains(v) { "{label(v)}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
