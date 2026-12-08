use super::{MenuState, SettingsButtonType, button_select};
use crate::{
    board::fonts::{FONT_NAMES, FontHandles, FontSetting, MATERIAL_SYMBOLS_KEY, NERD_FONT_KEY},
    menu::{ButtonBgBundle, ButtonTextBundle, menu_screen_root},
};

use bevy::{
    ecs::relationship::RelatedSpawner,
    input_focus::tab_navigation::TabGroup,
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb},
};

#[derive(Component)]
pub struct FontPreview;

#[derive(Component)]
pub struct ScrollContainer;

/// Component to identify main menu's buttons.
#[derive(Component)]
pub struct MenuButton(MenuButtonType);

/// Different types of buttons in the main menu.
#[derive(Clone)]
pub enum MenuButtonType {
    FontSelector(String),
}

impl MenuButtonType {
    pub fn spawn(self, font_handle: FontSource, label: String) -> impl Bundle {
        (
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
            Children::spawn(Spawn(ButtonTextBundle::new(label.as_str(), &font_handle))),
        )
    }

    /// System to handle main menu button interactions
    fn action(
        mut interaction_query: Query<(&Interaction, &MenuButton), Changed<Interaction>>,
        mut _menu_state: ResMut<NextState<MenuState>>,
    ) {
        for (interaction, menu_button) in &mut interaction_query {
            if matches!(*interaction, Interaction::Pressed) {
                let button_type = &menu_button.0;
                match button_type {
                    MenuButtonType::FontSelector(key) => {
                        info!("Selected font for preview: {key}");
                        // menu_state.set(MenuState::NewGame);
                    }
                }
            }
        }
    }
}

pub struct ThemeFontPlugin;

impl Plugin for ThemeFontPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MenuState::SettingsThemeFonts), setup)
            .add_systems(
                Update,
                SettingsButtonType::action.run_if(in_state(MenuState::SettingsThemeFonts)),
            )
            .add_systems(
                Update,
                button_select.run_if(in_state(MenuState::SettingsThemeFonts)),
            )
            .add_systems(
                Update,
                MenuButtonType::action.run_if(in_state(MenuState::SettingsThemeFonts)),
            );
    }
}

fn setup(mut commands: Commands, font_handles: Res<FontHandles>, font_settings: Res<FontSetting>) {
    let font_label = font_settings.selected;
    let font_handle = FontSource::Handle(font_handles.mapping[font_label].clone());
    commands
        .spawn((
            DespawnOnExit(MenuState::SettingsThemeFonts),
            menu_screen_root(),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    padding: UiRect::horizontal(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(5.0),
                    ..Default::default()
                },
                TabGroup::default(),
            ))
            .with_children(|options| {
                options.spawn((
                    Text::new("Font Selection"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(36.0),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ));
                options
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(100.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..Default::default()
                        },
                        BackgroundColor(Color::srgb(0.1, 0.1, 0.1)),
                    ))
                    .with_child((
                        FontPreview,
                        Text::new("0123456789ABCDEF"),
                        TextFont {
                            font: font_handle.clone(),
                            font_size: FontSize::Px(32.0),
                            ..Default::default()
                        },
                        TextColor(Color::WHITE),
                    ));
                options.spawn(scroll_area(&font_handles));
                SettingsButtonType::Back.spawn(options, &font_handle);
            });
        });
}

fn scroll_area(font_handles: &Res<FontHandles>) -> impl Bundle {
    let fonts = FONT_NAMES
        .iter()
        .filter(|n| !matches!(**n, MATERIAL_SYMBOLS_KEY | NERD_FONT_KEY))
        .collect::<Vec<&&str>>();
    let mut font_buttons = vec![];
    for font in fonts {
        let font_handle = FontSource::Handle(font_handles.mapping[font].clone());
        let name = display_name(font);
        font_buttons.push(MenuButtonType::FontSelector(font.to_string()).spawn(font_handle, name));
    }

    (
        Node {
            display: Display::Grid,
            width: Val::Percent(100.0),
            height: Val::Percent(50.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            grid_template_columns: vec![RepeatedGridTrack::flex(1, 1.), RepeatedGridTrack::auto(1)],
            grid_template_rows: vec![RepeatedGridTrack::auto(1)],
            ..Default::default()
        },
        ScrollContainer,
        Children::spawn(SpawnWith(|parent: &mut RelatedSpawner<ChildOf>| {
            let scroll_content_id = parent
                .spawn((
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(px(4)),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                    ScrollPosition(Vec2 { x: 0.0, y: 50.0 }),
                    Children::spawn(SpawnWith(|node: &mut RelatedSpawner<ChildOf>| {
                        for font_button in font_buttons {
                            node.spawn(font_button);
                        }
                    })),
                ))
                .id();

            // Vertical scrollbar
            parent.spawn((
                Node {
                    min_width: px(8),
                    grid_row: GridPlacement::start(1),
                    grid_column: GridPlacement::start(2),
                    ..default()
                },
                Scrollbar {
                    orientation: ControlOrientation::Vertical,
                    target: scroll_content_id,
                    min_thumb_length: 8.0,
                },
                Children::spawn(Spawn((
                    Hovered::default(),
                    BackgroundColor(Color::srgb(0.05, 0.05, 0.05)),
                    BorderColor::all(Color::srgb(0.22, 0.22, 0.22)),
                    ScrollbarThumb {
                        border_radius: BorderRadius::all(px(4)),
                        border: px(1).all(),
                    },
                ))),
            ));
        })),
    )
}
/// Converts a font key to a display name.
fn display_name(font_key: &str) -> String {
    let name = font_key.replace('-', " ");
    let name = name
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ");
    name
}
