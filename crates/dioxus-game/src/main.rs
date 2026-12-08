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
    use_page_events(app);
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

/// Page events from the browser (or desktop webview), sent to Rust as JSON:
/// `{"hidden": bool}` on visibility changes and `{"w": f64, "h": f64}` on resize.
const PAGE_EVENTS_JS: &str = r#"
    const size = () => dioxus.send({ w: window.innerWidth, h: window.innerHeight });
    window.addEventListener("resize", size);
    document.addEventListener("visibilitychange", () =>
        dioxus.send({ hidden: document.visibilityState === "hidden" }));
    size();
    await new Promise(() => {});
"#;

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum PageEvent {
    Visibility { hidden: bool },
    Size { w: f64, h: f64 },
}

/// Pause the clock (and save) while the page is hidden, and track the
/// viewport size for the "New game" size guard.
fn use_page_events(mut app: Signal<AppState>) {
    use_future(move || async move {
        let mut events = document::eval(PAGE_EVENTS_JS);
        while let Ok(event) = events.recv::<PageEvent>().await {
            match event {
                PageEvent::Visibility { hidden: true } => {
                    let what = app.write().pause_clock();
                    ui::persist(&app.read(), what);
                }
                PageEvent::Visibility { hidden: false } => app.write().resume_clock(),
                PageEvent::Size { w, h } => app.write().viewport = (w, h),
            }
        }
    });
}
