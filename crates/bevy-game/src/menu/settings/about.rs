use crate::board::fonts::{FontHandles, FontSetting};
use super::{MenuState, SettingsButtonType, button_select};

use bevy::prelude::*;

pub struct AboutPlugin;

impl Plugin for AboutPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MenuState::SettingsAbout), setup)
            .add_systems(
                Update,
                SettingsButtonType::action.run_if(in_state(MenuState::SettingsAbout)),
            )
            .add_systems(
                Update,
                button_select.run_if(in_state(MenuState::SettingsAbout)),
            );
    }
}

fn setup(
    mut commands: Commands,
    font_handles: Res<FontHandles>,
    font_settings: Res<FontSetting>,
) {
    let font_handle = FontSource::Handle(font_handles.mapping[font_settings.selected].clone());
    commands
        .spawn((
            DespawnOnExit(MenuState::SettingsAbout),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceAround,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..Default::default()
            },
            children![
                (
                    Text::new("About This Game"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(48.0),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ),
                (
                    Text::new(concat!(
                        "Version ",
                        env!("CARGO_PKG_VERSION"),
                        "\nDeveloped by Brendan Doherty"
                    )),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(32.0),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ),
            ],
        ))
        .with_children(|root| {
            SettingsButtonType::Back.spawn(root, &font_handle);
        });
}
