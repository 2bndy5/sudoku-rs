use super::MenuState;
use crate::{
    board::fonts::{FontHandles, FontSetting},
    menu::{ButtonBgBundle, button_select, menu_screen_root},
};

mod about;
use about::AboutPlugin;

mod theme;
use theme::ThemePlugin;

mod fonts;
use fonts::ThemeFontPlugin;

use bevy::{ecs::relationship::RelatedSpawnerCommands, prelude::*};

#[derive(Component)]
pub struct SettingsButton(SettingsButtonType);

#[derive(Copy, Clone)]
pub enum SettingsButtonType {
    Theme,
    Hints,
    Controls,
    About,
    Back,
}

impl SettingsButtonType {
    fn as_str(&self) -> &str {
        match self {
            SettingsButtonType::Theme => "Theme",
            SettingsButtonType::Hints => "Hints",
            SettingsButtonType::Controls => "Controls",
            SettingsButtonType::About => "About",
            SettingsButtonType::Back => "Back",
        }
    }

    fn spawn(self, node: &mut RelatedSpawnerCommands<'_, ChildOf>, font_handle: &FontSource) {
        let label = self.as_str();
        node.spawn((ButtonBgBundle::default(), SettingsButton(self)))
            .with_children(|b| {
                b.spawn(super::ButtonTextBundle::new(label, font_handle));
            });
    }

    /// System to handle menu button interactions
    fn action(
        mut interaction_query: Query<(&Interaction, &SettingsButton), Changed<Interaction>>,
        mut menu_state: ResMut<NextState<MenuState>>,
        current_menu: Res<State<MenuState>>,
    ) {
        for (interaction, menu_button) in &mut interaction_query {
            if matches!(*interaction, Interaction::Pressed) {
                let button_type = &menu_button.0;
                match *button_type {
                    SettingsButtonType::Theme => {
                        menu_state.set(MenuState::SettingsTheme);
                    }
                    SettingsButtonType::Hints => {
                        menu_state.set(MenuState::SettingsHints);
                    }
                    SettingsButtonType::Controls => {
                        menu_state.set(MenuState::SettingsControls);
                    }
                    SettingsButtonType::About => {
                        menu_state.set(MenuState::SettingsAbout);
                    }
                    SettingsButtonType::Back => match current_menu.get() {
                        MenuState::SettingsTheme
                        | MenuState::SettingsHints
                        | MenuState::SettingsControls
                        | MenuState::SettingsAbout => {
                            menu_state.set(MenuState::Settings);
                        }
                        MenuState::SettingsThemeFonts => {
                            menu_state.set(MenuState::SettingsTheme);
                        }
                        MenuState::Settings => {
                            menu_state.set(MenuState::Main);
                        }
                        _ => {}
                    },
                }
            }
        }
    }
}

/// Plugin to manage the settings' root menu.
pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        // Add systems and resources related to settings here
        app.add_plugins(AboutPlugin)
            .add_plugins(ThemePlugin)
            .add_plugins(ThemeFontPlugin)
            .add_systems(OnEnter(MenuState::Settings), setup_settings_menu)
            .add_systems(OnEnter(MenuState::SettingsHints), setup_hints_settings)
            .add_systems(
                OnEnter(MenuState::SettingsControls),
                setup_controls_settings,
            )
            .add_systems(Update, button_select.run_if(in_state(MenuState::Settings)))
            .add_systems(
                Update,
                button_select.run_if(in_state(MenuState::SettingsHints)),
            )
            .add_systems(
                Update,
                button_select.run_if(in_state(MenuState::SettingsControls)),
            )
            .add_systems(
                Update,
                SettingsButtonType::action.run_if(in_state(MenuState::Settings)),
            )
            .add_systems(
                Update,
                SettingsButtonType::action.run_if(in_state(MenuState::SettingsControls)),
            )
            .add_systems(
                Update,
                SettingsButtonType::action.run_if(in_state(MenuState::SettingsHints)),
            );
    }
}

/// Setup UI for main settings menu
fn setup_settings_menu(
    mut commands: Commands,
    font_handles: Res<FontHandles>,
    font_settings: Res<FontSetting>,
) {
    let font_handle = FontSource::Handle(font_handles.mapping[font_settings.selected].clone());
    commands
        .spawn((
            DespawnOnExit(MenuState::Settings),
            menu_screen_root(),
        ))
        .with_children(|parent| {
            parent
                .spawn((Node {
                    width: Val::Percent(100.0),
                    height: Val::Auto,
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..Default::default()
                },))
                .with_children(|menu| {
                    menu.spawn((
                        Text::new("Settings Menu"),
                        TextFont {
                            font_size: FontSize::Px(36.0),
                            ..Default::default()
                        },
                        TextColor(Color::WHITE),
                    ));
                    SettingsButtonType::Theme.spawn(menu, &font_handle);
                    SettingsButtonType::Hints.spawn(menu, &font_handle);
                    SettingsButtonType::Controls.spawn(menu, &font_handle);
                    SettingsButtonType::About.spawn(menu, &font_handle);
                    SettingsButtonType::Back.spawn(menu, &font_handle);
                });
        });
}

/// Setup UI for hints settings
fn setup_hints_settings(
    mut commands: Commands,
    font_handles: Res<FontHandles>,
    font_settings: Res<FontSetting>,
) {
    let font_handle = FontSource::Handle(font_handles.mapping[font_settings.selected].clone());
    commands
        .spawn((
            DespawnOnExit(MenuState::SettingsHints),
            menu_screen_root(),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("Hints Settings"),
                TextFont {
                    font: font_handle.clone(),
                    font_size: FontSize::Px(36.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
            SettingsButtonType::Back.spawn(root, &font_handle);
        });
}

/// Setup UI for controls settings
fn setup_controls_settings(
    mut commands: Commands,
    font_handles: Res<FontHandles>,
    font_settings: Res<FontSetting>,
) {
    let font_handle = FontSource::Handle(font_handles.mapping[font_settings.selected].clone());
    commands
        .spawn((
            DespawnOnExit(MenuState::SettingsControls),
            menu_screen_root(),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("Controls Settings"),
                TextFont {
                    font: font_handle.clone(),
                    font_size: FontSize::Px(36.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
            SettingsButtonType::Back.spawn(root, &font_handle);
        });
}
