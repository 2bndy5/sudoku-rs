use dioxus::prelude::*;

mod edges;
mod game;
mod generate;
mod platform;
mod save;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        h1 { "Sudoku" }
    }
}
