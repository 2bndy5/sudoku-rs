use dioxus::prelude::*;

mod edges;
mod game;
mod generate;
mod platform;
mod save;
mod ui;

use ui::AppState;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| {
        let mut state = AppState::default();
        let game = save::load().unwrap_or_else(|| generate::generate_game(Default::default()));
        state.activate(game);
        Signal::new(state)
    });
    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        ui::play::Play {}
    }
}
