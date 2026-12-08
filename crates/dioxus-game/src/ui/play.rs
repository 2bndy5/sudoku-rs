//! The playing screen: board plus controls, arranged by orientation in CSS.

use super::board::BoardView;
use super::controls::{Controls, control_columns};
use super::use_app;
use dioxus::prelude::*;

#[component]
pub fn Play() -> Element {
    let app = use_app();
    let n = app.read().game.as_ref().map_or(9, |g| g.max_cells());
    let (pcols, lcols) = control_columns(n);
    let prows = n.div_ceil(pcols);
    let lrows = n.div_ceil(lcols);
    rsx! {
        main {
            class: "play",
            style: "--pcols: {pcols}; --lcols: {lcols}; --prows: {prows}; --lrows: {lrows};",
            BoardView {}
            Controls {}
        }
    }
}
