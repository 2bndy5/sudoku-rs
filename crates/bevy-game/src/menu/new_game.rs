use bevy::{ecs::relationship::RelatedSpawnerCommands, prelude::*};
use sudoku_gen::Difficulty;

use super::{
    AppState, BackButton, ButtonBgBundle, ButtonTextBundle, MenuState, button_select,
    menu_screen_root,
};
use crate::board::{
    GameState,
    fonts::{FontHandles, FontSetting},
};

/// Resource to store the currently selected difficulty for a new game.
#[derive(Resource, Clone, Copy)]
pub struct SelectedDifficulty(pub Difficulty);

#[derive(Component)]
pub struct DifficultySelector(DifficultyOptions);

#[derive(Debug, Clone, Copy)]
enum DifficultyOptions {
    Easy,
    Medium,
    Hard,
    Expert,
}

impl DifficultyOptions {
    fn as_str(&self) -> &str {
        match self {
            DifficultyOptions::Easy => "Easy",
            DifficultyOptions::Medium => "Medium",
            DifficultyOptions::Hard => "Hard",
            DifficultyOptions::Expert => "Expert",
        }
    }

    fn spawn(self, node: &mut RelatedSpawnerCommands<'_, ChildOf>, font_handle: &FontSource) {
        let label = self.as_str();
        node.spawn((ButtonBgBundle::default(), DifficultySelector(self)))
            .with_children(|b| {
                b.spawn(ButtonTextBundle::new(label, font_handle));
            });
    }
}

impl From<DifficultyOptions> for Difficulty {
    fn from(option: DifficultyOptions) -> Self {
        match option {
            DifficultyOptions::Easy => Difficulty::Easy,
            DifficultyOptions::Medium => Difficulty::Medium,
            DifficultyOptions::Hard => Difficulty::Hard,
            DifficultyOptions::Expert => Difficulty::Expert,
        }
    }
}

pub struct NewGamePlugin;

impl Plugin for NewGamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MenuState::NewGame), setup_new_game_menu)
            .add_systems(Update, button_select.run_if(in_state(MenuState::NewGame)))
            .add_systems(
                Update,
                back_button_listen.run_if(in_state(MenuState::NewGame)),
            )
            .add_systems(Update, start_game.run_if(in_state(MenuState::NewGame)));
    }
}

fn setup_new_game_menu(
    mut commands: Commands,
    font_handles: Res<FontHandles>,
    font_settings: Res<FontSetting>,
) {
    let font_handle = FontSource::Handle(font_handles.mapping[font_settings.selected].clone());
    // Setup the new game menu UI here
    commands
        .spawn((DespawnOnExit(MenuState::NewGame), menu_screen_root()))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Auto,
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..Default::default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Text::new("Select Difficulty"),
                    TextFont {
                        font_size: FontSize::Px(40.0),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ));
                DifficultyOptions::Easy.spawn(parent, &font_handle);
                DifficultyOptions::Medium.spawn(parent, &font_handle);
                DifficultyOptions::Hard.spawn(parent, &font_handle);
                DifficultyOptions::Expert.spawn(parent, &font_handle);
                parent
                    .spawn((ButtonBgBundle::default(), BackButton))
                    .with_child(ButtonTextBundle::new("Back", &font_handle));
            });
        });
}

fn back_button_listen(
    mut interaction_query: Query<(&Interaction, &BackButton), Changed<Interaction>>,
    mut menu_state: ResMut<NextState<MenuState>>,
) {
    for (interaction, _) in &mut interaction_query {
        if matches!(*interaction, Interaction::Pressed) {
            menu_state.set(MenuState::Main);
        }
    }
}

fn start_game(
    mut interaction_query: Query<(&Interaction, &DifficultySelector), Changed<Interaction>>,
    mut commands: Commands,
    mut menu_state: ResMut<NextState<MenuState>>,
    mut game_state: ResMut<NextState<GameState>>,
    mut app_state: ResMut<NextState<AppState>>,
) {
    for (interaction, difficulty_selector) in &mut interaction_query {
        if matches!(*interaction, Interaction::Pressed) {
            let difficulty: Difficulty = difficulty_selector.0.into();
            // Store the selected difficulty so the loading system can generate the board
            commands.insert_resource(SelectedDifficulty(difficulty));
            menu_state.set(MenuState::Hidden);
            app_state.set(AppState::Game);
            game_state.set(GameState::Loading);
        }
    }
}
