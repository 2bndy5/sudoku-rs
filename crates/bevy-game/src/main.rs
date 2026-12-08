use bevy::{
    prelude::*,
    settings::{SaveSettingsSync, SettingsPlugin},
    window::{WindowCloseRequested, WindowResolution},
};
mod menu;
use menu::{AppState, MenuPlugins};
mod board;
use board::{CachePlugin, FontsPlugin, GameScenePlugin, GameState, LoadingPlugin};

use crate::menu::SplashPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(600, 800),
                title: "Sudoku-rs".to_string(),
                resize_constraints: WindowResizeConstraints {
                    min_width: 600.0,
                    min_height: 800.0,
                    max_width: f32::INFINITY,
                    max_height: f32::INFINITY,
                },
                ..Default::default()
            }),
            ..Default::default()
        }))
        .init_state::<AppState>()
        .init_state::<GameState>()
        .add_plugins(SplashPlugin)
        .add_plugins(LoadingPlugin)
        .add_plugins(SettingsPlugin::new("com.2bndy5.sudoku-game"))
        .add_plugins(FontsPlugin)
        .add_plugins(MenuPlugins)
        .add_plugins(CachePlugin)
        .add_plugins(GameScenePlugin)
        .add_systems(Update, on_window_close)
        .run();
}

fn on_window_close(mut close: MessageReader<WindowCloseRequested>, mut commands: Commands) {
    // Save settings immediately, then quit.
    if let Some(_close_event) = close.read().next() {
        commands.queue(SaveSettingsSync::IfChanged);
        commands.write_message(AppExit::Success);
    }
}
