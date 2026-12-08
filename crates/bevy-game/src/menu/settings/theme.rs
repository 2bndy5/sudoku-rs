use super::{MenuState, SettingsButtonType, button_select};
use crate::{
    board::fonts::{FontHandles, FontSetting},
    menu::{ButtonBgBundle, ButtonTextBundle, menu_screen_root},
};

use bevy::{ecs::relationship::RelatedSpawnerCommands, prelude::*};

/// Component to identify main menu's buttons.
#[derive(Component)]
pub struct MenuButton(MenuButtonType);

/// Different types of buttons in the main menu.
#[derive(Copy, Clone)]
pub enum MenuButtonType {
    FontSelector,
}

impl MenuButtonType {
    fn as_str(&self) -> &str {
        match self {
            MenuButtonType::FontSelector => "Font Selected",
        }
    }

    pub fn spawn(
        self,
        node: &mut RelatedSpawnerCommands<'_, ChildOf>,
        font_handle: &FontSource,
        value: &str,
    ) {
        let label = format!("{}: {value}", self.as_str());
        node.spawn((
            ButtonBgBundle {
                node: Node {
                    min_width: Val::Percent(60.0),
                    min_height: Val::Px(50.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    border: UiRect::all(Val::Px(6.0)),
                    margin: UiRect::all(Val::Px(10.0)),
                    padding: UiRect::left(Val::Px(15.0)).with_right(Val::Px(15.0)),
                    ..Default::default()
                },
                ..default()
            },
            MenuButton(self),
        ))
        .with_children(|b| {
            b.spawn(ButtonTextBundle::new(label.as_str(), font_handle));
        });
    }

    /// System to handle main menu button interactions
    fn action(
        mut interaction_query: Query<(&Interaction, &MenuButton), Changed<Interaction>>,
        mut menu_state: ResMut<NextState<MenuState>>,
    ) {
        for (interaction, menu_button) in &mut interaction_query {
            if matches!(*interaction, Interaction::Pressed) {
                let button_type = menu_button.0;
                match button_type {
                    MenuButtonType::FontSelector => {
                        menu_state.set(MenuState::SettingsThemeFonts);
                    }
                }
            }
        }
    }
}

pub struct ThemePlugin;

impl Plugin for ThemePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MenuState::SettingsTheme), setup)
            .add_systems(
                Update,
                SettingsButtonType::action.run_if(in_state(MenuState::SettingsTheme)),
            )
            .add_systems(
                Update,
                button_select.run_if(in_state(MenuState::SettingsTheme)),
            )
            .add_systems(
                Update,
                MenuButtonType::action.run_if(in_state(MenuState::SettingsTheme)),
            );
    }
}

fn setup(mut commands: Commands, font_handles: Res<FontHandles>, font_settings: Res<FontSetting>) {
    let font_label = font_settings.selected;
    let font_handle = FontSource::Handle(font_handles.mapping[font_label].clone());
    commands
        .spawn((DespawnOnExit(MenuState::SettingsTheme), menu_screen_root()))
        .with_children(|root| {
            root.spawn((Node {
                width: Val::Percent(100.0),
                height: Val::Auto,
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(10.0),
                ..Default::default()
            },))
                .with_children(|options| {
                    options.spawn((
                        Text::new("Theme Settings"),
                        TextFont {
                            font: font_handle.clone(),
                            font_size: FontSize::Px(36.0),
                            ..Default::default()
                        },
                        TextColor(Color::WHITE),
                    ));
                    MenuButtonType::FontSelector.spawn(options, &font_handle, &font_label);
                    SettingsButtonType::Back.spawn(options, &font_handle);
                });
        });
}
