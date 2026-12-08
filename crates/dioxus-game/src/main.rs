use dioxus::prelude::*;

mod edges;
mod game;
mod generate;
mod platform;
mod save;
mod ui;

use ui::{AppState, Screen};

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let app = use_context_provider(|| {
        let mut state = AppState::default();
        state.game = save::load();
        Signal::new(state)
    });
    let screen = app.read().screen;
    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        match screen {
            Screen::Home => rsx! { ui::menus::Home {} },
            Screen::NewGame => rsx! { ui::menus::NewGameMenu {} },
            Screen::Generating(opts) => rsx! { ui::menus::Generating { opts } },
            Screen::Playing | Screen::Solved => rsx! { ui::play::Play {} },
        }
    }
}
