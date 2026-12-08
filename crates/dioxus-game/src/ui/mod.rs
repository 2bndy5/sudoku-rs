//! Shared UI state and the screens built on it.

pub mod board;
pub mod controls;
pub mod menus;
pub mod play;

use crate::game::{Game, Input, TapOutcome};
use crate::generate::NewGameOptions;
use dioxus::prelude::*;
use sudoku_gen::Coord;
use web_time::Instant;

/// Which screen is shown.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Screen {
    #[default]
    Home,
    NewGame,
    Generating(NewGameOptions),
    Playing,
    Solved,
}

/// What the caller should do with storage after a state change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Persist {
    Save,
    Clear,
}

/// All UI state, shared through a context [`Signal`].
#[derive(Clone, Debug)]
pub struct AppState {
    pub screen: Screen,
    pub game: Option<Game>,
    /// The last rejected cell and a counter that restarts its animation.
    pub shake: Option<(Coord, u32)>,
    /// The game's elapsed time when the clock last (re)started, and when that
    /// was; `None` while the clock is paused (page hidden).
    clock: (u64, Option<Instant>),
    /// The page's size in CSS px; (0, 0) until measured.
    pub viewport: (f64, f64),
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            screen: Screen::default(),
            game: None,
            shake: None,
            clock: (0, Some(Instant::now())),
            viewport: (0.0, 0.0),
        }
    }
}

impl AppState {
    /// Start (or resume) playing `game`.
    pub fn activate(&mut self, game: Game) {
        self.clock = (game.elapsed_secs, Some(Instant::now()));
        self.game = Some(game);
        self.shake = None;
        self.screen = Screen::Playing;
    }

    /// Continue the saved game, if any.
    pub fn resume(&mut self) -> bool {
        match self.game.take() {
            Some(game) if !game.is_solved() => {
                self.activate(game);
                true
            }
            other => {
                self.game = other;
                false
            }
        }
    }

    /// Leave the current game for the Home screen (it stays resumable).
    pub fn go_home(&mut self) -> Option<Persist> {
        self.sync_elapsed();
        self.screen = Screen::Home;
        self.shake = None;
        self.game
            .as_ref()
            .filter(|g| !g.is_solved())
            .map(|_| Persist::Save)
    }

    /// Enter the "Generating" screen. Returns `false` (and changes nothing)
    /// if a generation is already in progress.
    pub fn start_generation(&mut self, opts: NewGameOptions) -> bool {
        if matches!(self.screen, Screen::Generating(_)) {
            return false;
        }
        self.screen = Screen::Generating(opts);
        true
    }

    /// Show a freshly generated game.
    pub fn finish_generation(&mut self, game: Game) {
        self.activate(game);
    }

    pub fn select(&mut self, input: Input) {
        if let Some(game) = self.game.as_mut() {
            game.select(input);
        }
    }

    pub fn toggle_notes(&mut self) {
        if let Some(game) = self.game.as_mut() {
            game.toggle_notes();
        }
    }

    /// Update the game's elapsed time from the clock.
    pub fn sync_elapsed(&mut self) {
        let (base, since) = self.clock;
        if let Some(game) = self.game.as_mut() {
            game.elapsed_secs = base + since.map_or(0, |t| t.elapsed().as_secs());
        }
    }

    /// Stop the clock (the page was hidden). Asks to save an unfinished game
    /// so the time played so far isn't lost.
    pub fn pause_clock(&mut self) -> Option<Persist> {
        self.sync_elapsed();
        if let Some(game) = self.game.as_ref() {
            self.clock = (game.elapsed_secs, None);
        }
        let unfinished = self.game.as_ref().is_some_and(|g| !g.is_solved());
        (unfinished && matches!(self.screen, Screen::Playing)).then_some(Persist::Save)
    }

    /// Restart the clock (the page is visible again).
    pub fn resume_clock(&mut self) {
        if self.clock.1.is_none() {
            self.clock.1 = Some(Instant::now());
        }
    }

    fn after_change(&mut self) -> Persist {
        self.sync_elapsed();
        if self.game.as_ref().is_some_and(Game::is_solved) {
            self.screen = Screen::Solved;
            Persist::Clear
        } else {
            Persist::Save
        }
    }

    /// Tap a cell with the selected input.
    pub fn tap(&mut self, coord: Coord) -> Option<Persist> {
        let outcome = self.game.as_mut()?.tap(coord);
        match outcome {
            TapOutcome::Changed => Some(self.after_change()),
            TapOutcome::Rejected => {
                let nonce = self.shake.map_or(0, |(_, n)| n) + 1;
                self.shake = Some((coord, nonce));
                None
            }
            TapOutcome::Ignored => None,
        }
    }

    pub fn undo(&mut self) -> Option<Persist> {
        if self.game.as_mut()?.undo() {
            Some(self.after_change())
        } else {
            None
        }
    }
}

/// Apply a [`Persist`] request to storage.
pub fn persist(state: &AppState, what: Option<Persist>) {
    match (what, state.game.as_ref()) {
        (Some(Persist::Save), Some(game)) => crate::save::store(game),
        (Some(Persist::Clear), _) => crate::save::clear(),
        _ => {}
    }
}

/// The shared app state.
pub fn use_app() -> Signal<AppState> {
    use_context::<Signal<AppState>>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::generate_game;
    use sudoku_gen::Difficulty;

    fn playing(size: u8) -> AppState {
        let game = generate_game(NewGameOptions {
            size,
            irregular: false,
            difficulty: Difficulty::Easy,
        });
        let mut st = AppState::default();
        st.activate(game);
        st
    }

    fn blanks(g: &Game) -> Vec<(Coord, u8)> {
        let n = g.max_cells() as usize;
        let mut out = vec![];
        for row in 0..n {
            for col in 0..n {
                let c = Coord { row, col };
                if g.cells[row][col].value.is_none() {
                    out.push((c, g.solution_value(c).unwrap()));
                }
            }
        }
        out
    }

    #[test]
    fn activate_switches_to_playing() {
        let st = playing(4);
        assert_eq!(st.screen, Screen::Playing);
        assert!(st.game.is_some());
    }

    #[test]
    fn changed_tap_asks_to_save() {
        let mut st = playing(4);
        let (c, v) = blanks(st.game.as_ref().unwrap())[0];
        st.select(Input::Number(v));
        assert_eq!(st.tap(c), Some(Persist::Save));
        assert_eq!(st.shake, None);
    }

    #[test]
    fn rejected_tap_bumps_shake_nonce() {
        let mut st = playing(4);
        let g = st.game.as_ref().unwrap();
        let n = g.max_cells() as usize;
        let given = (0..n * n)
            .map(|i| Coord {
                row: i / n,
                col: i % n,
            })
            .find(|c| g.cells[c.row][c.col].given)
            .unwrap();
        let other = (g.cells[given.row][given.col].value.unwrap() + 1) % n as u8;
        st.select(Input::Number(other));
        assert_eq!(st.tap(given), None);
        assert_eq!(st.shake, Some((given, 1)));
        st.tap(given);
        assert_eq!(st.shake, Some((given, 2)));
    }

    #[test]
    fn solving_moves_to_solved_and_clears_save() {
        let mut st = playing(4);
        let blanks = blanks(st.game.as_ref().unwrap());
        let (last, rest) = blanks.split_last().unwrap();
        for (c, v) in rest {
            st.select(Input::Number(*v));
            assert_eq!(st.tap(*c), Some(Persist::Save));
            st.select(Input::Number(*v));
        }
        st.select(Input::Number(last.1));
        assert_eq!(st.tap(last.0), Some(Persist::Clear));
        assert_eq!(st.screen, Screen::Solved);
    }

    #[test]
    fn undo_asks_to_save_only_when_something_changed() {
        let mut st = playing(4);
        assert_eq!(st.undo(), None);
        let (c, v) = blanks(st.game.as_ref().unwrap())[0];
        st.select(Input::Number(v));
        st.tap(c);
        assert_eq!(st.undo(), Some(Persist::Save));
    }

    #[test]
    fn start_generation_is_idempotent() {
        let mut st = AppState::default();
        let opts = NewGameOptions {
            size: 16,
            ..Default::default()
        };
        assert!(st.start_generation(opts));
        assert_eq!(st.screen, Screen::Generating(opts));
        assert!(!st.start_generation(NewGameOptions::default()));
        assert_eq!(st.screen, Screen::Generating(opts));
        let game = generate_game(opts);
        st.finish_generation(game);
        assert_eq!(st.screen, Screen::Playing);
    }

    #[test]
    fn resume_requires_a_saved_game() {
        let mut st = AppState::default();
        assert!(!st.resume());
        assert_eq!(st.screen, Screen::Home);
        st.game = Some(generate_game(NewGameOptions {
            size: 4,
            ..Default::default()
        }));
        assert!(st.resume());
        assert_eq!(st.screen, Screen::Playing);
    }

    #[test]
    fn going_home_keeps_the_game_resumable() {
        let mut st = playing(4);
        let (c, v) = blanks(st.game.as_ref().unwrap())[0];
        st.select(Input::Number(v));
        st.tap(c);
        assert_eq!(st.go_home(), Some(Persist::Save));
        assert_eq!(st.screen, Screen::Home);
        assert!(st.resume());
        assert_eq!(st.game.as_ref().unwrap().cells[c.row][c.col].value, Some(v));
    }

    #[test]
    fn clock_stops_while_paused() {
        let mut st = playing(4);
        st.pause_clock();
        let frozen = st.game.as_ref().unwrap().elapsed_secs;
        std::thread::sleep(std::time::Duration::from_millis(1100));
        st.sync_elapsed();
        assert_eq!(st.game.as_ref().unwrap().elapsed_secs, frozen);
        st.resume_clock();
        std::thread::sleep(std::time::Duration::from_millis(1100));
        st.sync_elapsed();
        assert_eq!(st.game.as_ref().unwrap().elapsed_secs, frozen + 1);
    }

    #[test]
    fn pausing_asks_to_save_an_unfinished_game() {
        let mut st = playing(4);
        assert_eq!(st.pause_clock(), Some(Persist::Save));
        st.screen = Screen::Home;
        st.game = None;
        assert_eq!(st.pause_clock(), None);
    }
}
