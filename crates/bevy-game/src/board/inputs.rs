use bevy::prelude::*;
use bevy::{ecs::relationship::RelatedSpawnerCommands, ui_widgets::Button, window::WindowResized};

use crate::board::cache::AppCache;
use crate::board::fonts::{FontHandles, FontSetting, MATERIAL_SYMBOLS_KEY};

use super::GameState;
use super::scene::{GameBoard, ResponsiveLayout};

const LANDSCAPE_THRESHOLD: f32 = 1.2; // aspect ratio threshold (width/height)

#[derive(Component)]
pub struct InputPanel;

#[derive(Component)]
pub struct NumberGrid;

#[derive(Component)]
pub struct ActionButtonsContainer;

/// Marker for input buttons
#[derive(Component)]
#[allow(dead_code)]
pub struct InputButton(pub InputAction);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputAction {
    Number(u8),
    Undo,
    Erase,
    PencilMode,
    Hint,
    Check,
}

pub struct InputsPlugin;

impl Plugin for InputsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            update_responsive_layout.run_if(in_state(GameState::Playing)),
        );
    }
}

/// Spawn the input controls panel.
pub fn spawn_input_panel(
    parent: &mut RelatedSpawnerCommands<'_, bevy::prelude::ChildOf>,
    max_cells: u8,
    font_handles: &Res<FontHandles>,
    font_settings: &Res<FontSetting>,
) {
    parent
        .spawn((
            InputPanel,
            Node {
                height: Val::VMin(20.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column, // Default to portrait
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(20.0)),
                row_gap: Val::Px(15.0),
                column_gap: Val::Px(15.0),
                ..Default::default()
            },
        ))
        .with_children(|panel| {
            let font_handle =
                FontSource::Handle(font_handles.mapping[font_settings.selected].clone());
            // Number grid
            spawn_number_grid(panel, max_cells, font_handle);
            let symbol_font =
                FontSource::Handle(font_handles.mapping[MATERIAL_SYMBOLS_KEY].clone());
            // Action buttons
            spawn_action_buttons(panel, symbol_font);
        });
}

/// Spawn the number grid (responsive grid layout)
///
/// Initial layout will be portrait because of window default resolution.
fn spawn_number_grid(
    panel: &mut RelatedSpawnerCommands<'_, bevy::prelude::ChildOf>,
    max_cells: u8,
    font_handle: FontSource,
) {
    panel
        .spawn((
            NumberGrid,
            Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::max_content(
                    (max_cells as f32 / 2.0).ceil() as u16,
                ),
                grid_template_rows: RepeatedGridTrack::max_content(2),
                column_gap: Val::Px(5.0),
                row_gap: Val::Px(5.0),
                ..Default::default()
            },
        ))
        .with_children(|grid| {
            let (start, end) = if max_cells <= 9 {
                (1, max_cells + 1)
            } else {
                (0, max_cells)
            };
            for num in start..end {
                spawn_button(
                    grid,
                    &format!("{}", num),
                    InputAction::Number(num),
                    font_handle.clone(),
                );
            }
        });
}

/// Spawn the action buttons container (responsive flex layout).
///
/// Each button label is a single Material Symbols Rounded codepoint.  The
/// symbol font is applied later by [`apply_action_button_font`] via the
/// [`ActionButtonText`] marker component.
fn spawn_action_buttons(
    panel: &mut RelatedSpawnerCommands<'_, bevy::prelude::ChildOf>,
    font_handle: FontSource,
) {
    panel
        .spawn((
            ActionButtonsContainer,
            Node {
                flex_direction: FlexDirection::Row, // Default to portrait
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                row_gap: Val::Px(5.0),
                ..Default::default()
            },
        ))
        .with_children(|container| {
            // Labels are Material Symbols Rounded code points:
            //   undo               U+E166
            //   delete_forever     U+E92B
            //   edit               U+E3C9
            //   lightbulb          U+E0F0
            //   check_circle       U+E86C
            spawn_button(
                container,
                "\u{E166}",
                InputAction::Undo,
                font_handle.clone(),
            );
            spawn_button(
                container,
                "\u{E92B}",
                InputAction::Erase,
                font_handle.clone(),
            );
            spawn_button(
                container,
                "\u{E3C9}",
                InputAction::PencilMode,
                font_handle.clone(),
            );
            spawn_button(
                container,
                "\u{E0F0}",
                InputAction::Hint,
                font_handle.clone(),
            );
            spawn_button(
                container,
                "\u{E86C}",
                InputAction::Check,
                font_handle.clone(),
            );
        });
}

/// Spawn a number input button.
fn spawn_button(
    parent: &mut RelatedSpawnerCommands<'_, bevy::prelude::ChildOf>,
    label: &str,
    action: InputAction,
    font_handle: FontSource,
) {
    parent
        .spawn((
            InputButton(action),
            Button,
            Node {
                // width: Val::VMin(10.0),
                height: Val::VMin(8.5),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(4.0)),
                border: UiRect::all(Val::Px(2.0)),
                aspect_ratio: Some(1.0),
                ..Default::default()
            },
            BorderColor::all(Color::srgb(0.4, 0.4, 0.4)),
            BackgroundColor(Color::srgba(0.4, 0.4, 0.4, 0.2)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::VMin(6.0),
                    font: font_handle,
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

/// Update the responsive layout based on window size
#[allow(
    clippy::type_complexity,
    reason = "Need to query several nodes for layout updates"
)]
fn update_responsive_layout(
    mut window_event: MessageReader<WindowResized>,
    mut queries: ParamSet<(
        Query<&mut Node, With<ResponsiveLayout>>,
        Query<&mut Node, With<GameBoard>>,
        Query<&mut Node, With<InputPanel>>,
        Query<&mut Node, With<NumberGrid>>,
        Query<&mut Node, With<ActionButtonsContainer>>,
    )>,
    cache: Res<AppCache>,
) {
    let max_cells = match cache.unfinished_game.as_ref() {
        Some(cached_puzzle) => cached_puzzle.puzzle.size.max_cells(),
        None => return, // No game in progress, skip layout update
    };
    for event in window_event.read() {
        let aspect_ratio = event.width / event.height;
        let is_landscape = aspect_ratio > LANDSCAPE_THRESHOLD;

        // Update game container layout
        if let Ok(mut container_node) = queries.p0().single_mut() {
            if is_landscape {
                // Landscape: board and inputs side-by-side (row)
                container_node.flex_direction = FlexDirection::Row;
            } else {
                // Portrait: board above inputs (column)
                container_node.flex_direction = FlexDirection::Column;
            }
        }

        let min_window_dimension = event.width.min(event.height) - 30.0;

        // Update game board layout
        if let Ok(mut board_node) = queries.p1().single_mut() {
            // Landscape: board ideally takes 80% width
            // Portrait: board ideally takes 80% height
            // - 60.0 for padding (30.0 each side)
            let max_board_dimension = min_window_dimension * 0.8;
            board_node.width = Val::Px(max_board_dimension);
            board_node.height = Val::Px(max_board_dimension);
        }

        // Update input panel layout
        if let Ok(mut panel_node) = queries.p2().single_mut() {
            if is_landscape {
                // Landscape: number grid and action buttons side-by-side (row)
                panel_node.flex_direction = FlexDirection::Row;
                panel_node.height = Val::Percent(100.0);
                panel_node.width = Val::Px(min_window_dimension * 0.2);
            } else {
                // Portrait: number grid above action buttons (column)
                panel_node.flex_direction = FlexDirection::Column;
                panel_node.height = Val::Px(min_window_dimension * 0.2);
                panel_node.width = Val::Percent(100.0);
            }
        }

        // Update number grid layout
        if let Ok(mut grid_node) = queries.p3().single_mut() {
            let max_track_cells = (max_cells as f32 / 2.0).ceil() as u16;
            if is_landscape {
                // Landscape: 2 columns, 5 rows
                grid_node.grid_template_columns = RepeatedGridTrack::max_content(2);
                grid_node.grid_template_rows = RepeatedGridTrack::max_content(max_track_cells);
            } else {
                // Portrait: 5 columns, 2 rows
                grid_node.grid_template_columns = RepeatedGridTrack::max_content(max_track_cells);
                grid_node.grid_template_rows = RepeatedGridTrack::max_content(2);
            }
        }

        // Update action buttons layout
        if let Ok(mut action_node) = queries.p4().single_mut() {
            if is_landscape {
                // Landscape: buttons in a column
                action_node.flex_direction = FlexDirection::Column;
            } else {
                // Portrait: buttons in a row
                action_node.flex_direction = FlexDirection::Row;
            }
        }
    }
}
