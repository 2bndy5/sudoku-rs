//! Persisting a game between visits.
//!
//! The save format is plain data (not `Board`'s text format, which drops
//! notes and only parses regular boards). Web builds use `localStorage`;
//! native builds use a JSON file in the platform data directory.

use crate::game::{Game, PlayerCell};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use sudoku_gen::{Board, BoardSize, Coord, Difficulty, IrregularMap, Notes, RegionKind};

const VERSION: u32 = 1;
#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "sudoku-rs.save";

/// The serialized form of a [`Game`].
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SaveData {
    pub version: u32,
    pub size: u8,
    /// Region index per cell; `None` for regular boards.
    pub regions: Option<Vec<Vec<u8>>>,
    pub values: Vec<Vec<Option<u8>>>,
    /// Note bitmasks per cell (see [`Notes::bits()`]).
    pub notes: Vec<Vec<u16>>,
    pub given: Vec<Vec<bool>>,
    pub solution: Vec<Vec<u8>>,
    pub difficulty: String,
    pub errors: u32,
    pub elapsed_secs: u64,
    pub region_hues: Vec<u16>,
}

fn grid<T>(n: usize, f: impl Fn(Coord) -> T) -> Vec<Vec<T>> {
    (0..n)
        .map(|row| (0..n).map(|col| f(Coord { row, col })).collect())
        .collect()
}

fn is_square<T>(g: &[Vec<T>], n: usize) -> bool {
    g.len() == n && g.iter().all(|r| r.len() == n)
}

impl From<&Game> for SaveData {
    fn from(game: &Game) -> Self {
        let n = game.max_cells() as usize;
        let cell = |c: Coord| game.cells[c.row][c.col];
        Self {
            version: VERSION,
            size: game.max_cells(),
            regions: match game.kind {
                RegionKind::Regular => None,
                RegionKind::Irregular { .. } => Some(grid(n, |c| game.region_of(c))),
            },
            values: grid(n, |c| cell(c).value),
            notes: grid(n, |c| cell(c).notes.bits()),
            given: grid(n, |c| cell(c).given),
            solution: grid(n, |c| game.solution_value(c).unwrap_or(0)),
            difficulty: game.difficulty.as_str().to_string(),
            errors: game.errors,
            elapsed_secs: game.elapsed_secs,
            region_hues: game.region_hues.clone(),
        }
    }
}

impl SaveData {
    /// Rebuild the game; `None` if the data is inconsistent.
    pub fn into_game(self) -> Option<Game> {
        if self.version != VERSION {
            return None;
        }
        let size = BoardSize::from(self.size);
        let n = size.max_cells() as usize;
        let max = n as u8;
        if n != self.size as usize
            || !is_square(&self.values, n)
            || !is_square(&self.notes, n)
            || !is_square(&self.given, n)
            || !is_square(&self.solution, n)
            || self.region_hues.len() != n
            || self.solution.iter().flatten().any(|v| *v >= max)
            || self.values.iter().flatten().flatten().any(|v| *v >= max)
        {
            return None;
        }
        let kind = match self.regions {
            None => RegionKind::Regular,
            Some(regions) if n <= 9 && is_square(&regions, n) => RegionKind::Irregular {
                map: IrregularMap::new(regions).ok()?,
            },
            Some(_) => return None,
        };
        let difficulty = Difficulty::from_str(&self.difficulty).ok()?;
        let mut solution = Board::new(&size, kind.clone());
        for (row, values) in self.solution.iter().enumerate() {
            for (col, v) in values.iter().enumerate() {
                solution.set_cell(Coord { row, col }, *v);
            }
        }
        // Only bits for values 0..n are meaningful.
        let note_mask = ((1u32 << n) - 1) as u16;
        let mut game = Game::from_puzzle(&solution, solution.clone(), difficulty, self.region_hues);
        for row in 0..n {
            for col in 0..n {
                let value = self.values[row][col];
                let given = self.given[row][col];
                let solved_value = self.solution[row][col];
                if given && value != Some(solved_value) {
                    return None;
                }
                game.cells[row][col] = PlayerCell {
                    value,
                    notes: Notes::from_bits(self.notes[row][col] & note_mask),
                    given,
                    wrong: value.is_some_and(|v| v != solved_value),
                };
            }
        }
        game.errors = self.errors;
        game.elapsed_secs = self.elapsed_secs;
        Some(game)
    }
}

/// Serialize `game` to JSON.
pub fn to_json(game: &Game) -> String {
    serde_json::to_string(&SaveData::from(game)).unwrap_or_default()
}

/// Parse a game saved with [`to_json()`]; `None` on any problem.
pub fn from_json(s: &str) -> Option<Game> {
    serde_json::from_str::<SaveData>(s).ok()?.into_game()
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(not(target_arch = "wasm32"))]
fn save_path() -> Option<std::path::PathBuf> {
    Some(dirs::data_dir()?.join("sudoku-rs").join("dioxus-save.json"))
}

/// Load the saved game, if there is a valid one.
pub fn load() -> Option<Game> {
    #[cfg(target_arch = "wasm32")]
    let json = storage()?.get_item(STORAGE_KEY).ok()??;
    #[cfg(not(target_arch = "wasm32"))]
    let json = std::fs::read_to_string(save_path()?).ok()?;
    from_json(&json)
}

/// Save `game` (best effort; failures are logged, never fatal).
pub fn store(game: &Game) {
    let json = to_json(game);
    #[cfg(target_arch = "wasm32")]
    {
        let ok = storage().is_some_and(|s| s.set_item(STORAGE_KEY, &json).is_ok());
        if !ok {
            dioxus::logger::tracing::warn!("could not save the game to localStorage");
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let result = save_path()
            .ok_or_else(|| std::io::Error::other("no data directory"))
            .and_then(|path| {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                std::fs::write(path, json)
            });
        if let Err(e) = result {
            dioxus::logger::tracing::warn!("could not save the game: {e}");
        }
    }
}

/// Delete the saved game.
pub fn clear() {
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = storage() {
        let _ = s.remove_item(STORAGE_KEY);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = save_path() {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Input;
    use crate::generate::{NewGameOptions, generate_game};

    fn c(row: usize, col: usize) -> Coord {
        Coord { row, col }
    }

    /// Find the first empty cell and its solution value.
    fn blanks(g: &Game) -> Vec<(Coord, u8)> {
        let n = g.max_cells() as usize;
        let mut out = vec![];
        for row in 0..n {
            for col in 0..n {
                if g.cells[row][col].value.is_none() {
                    out.push((c(row, col), g.solution_value(c(row, col)).unwrap()));
                }
            }
        }
        out
    }

    fn played(size: u8, irregular: bool) -> Game {
        let mut g = generate_game(NewGameOptions {
            size,
            irregular,
            difficulty: Difficulty::Easy,
        });
        let b = blanks(&g);
        let n = g.max_cells();
        // a correct value
        g.select(Input::Number(b[0].1));
        g.tap(b[0].0);
        // a wrong value
        g.select(Input::Number((b[1].1 + 1) % n));
        g.tap(b[1].0);
        // a note
        g.toggle_notes();
        g.select(Input::Number(0));
        g.tap(b[2].0);
        g.elapsed_secs = 42;
        g
    }

    fn assert_same(a: &Game, b: &Game) {
        let n = a.max_cells() as usize;
        assert_eq!(b.max_cells() as usize, n);
        assert_eq!(a.cells, b.cells);
        assert_eq!(a.errors, b.errors);
        assert_eq!(a.elapsed_secs, b.elapsed_secs);
        assert_eq!(a.region_hues, b.region_hues);
        assert_eq!(a.difficulty, b.difficulty);
        for row in 0..n {
            for col in 0..n {
                assert_eq!(a.solution_value(c(row, col)), b.solution_value(c(row, col)));
                assert_eq!(a.region_of(c(row, col)), b.region_of(c(row, col)));
            }
        }
    }

    #[test]
    fn round_trip_regular() {
        let g = played(9, false);
        let back = from_json(&to_json(&g)).expect("save should load");
        assert_same(&g, &back);
        assert!(back.history.is_empty());
        assert_eq!(back.selected, None);
        assert!(!back.notes_mode);
    }

    #[test]
    fn round_trip_irregular() {
        let g = played(6, true);
        assert!(matches!(g.kind, RegionKind::Irregular { .. }));
        let back = from_json(&to_json(&g)).expect("save should load");
        assert_same(&g, &back);
    }

    #[test]
    fn round_trip_hex_board() {
        let g = played(16, false);
        let back = from_json(&to_json(&g)).expect("save should load");
        assert_same(&g, &back);
    }

    #[test]
    fn load_rejects_garbage() {
        assert!(from_json("not json").is_none());
        assert!(from_json("{}").is_none());
        let g = played(4, false);
        let mut v: serde_json::Value = serde_json::from_str(&to_json(&g)).unwrap();
        v["version"] = 2.into();
        assert!(from_json(&v.to_string()).is_none());
    }

    #[test]
    fn load_masks_out_of_range_note_bits() {
        let g = played(4, false);
        let mut data = SaveData::from(&g);
        let (r, c) = (0..4)
            .flat_map(|r| (0..4).map(move |c| (r, c)))
            .find(|&(r, c)| data.values[r][c].is_none())
            .unwrap();
        data.notes[r][c] = 0b1111_0000 | 0b0001; // values 4..7 don't exist on 4x4
        let back = data.into_game().unwrap();
        let notes: Vec<u8> = back.cells[r][c].notes.iter().collect();
        assert_eq!(notes, vec![0]);
    }

    #[test]
    fn load_rejects_givens_that_differ_from_solution() {
        let g = played(4, false);
        let mut data = SaveData::from(&g);
        let (r, c) = (0..4)
            .flat_map(|r| (0..4).map(move |c| (r, c)))
            .find(|&(r, c)| data.given[r][c])
            .unwrap();
        data.values[r][c] = Some((data.solution[r][c] + 1) % 4);
        assert!(data.into_game().is_none());
    }

    #[test]
    fn load_rejects_mismatched_dims() {
        let g = played(4, false);
        let mut data = SaveData::from(&g);
        data.values.pop();
        assert!(data.into_game().is_none());

        let mut data = SaveData::from(&g);
        data.size = 5;
        assert!(data.into_game().is_none());

        let mut data = SaveData::from(&g);
        data.region_hues.pop();
        assert!(data.into_game().is_none());

        let mut data = SaveData::from(&g);
        data.solution[0][0] = 4; // out of range for 4x4
        assert!(data.into_game().is_none());
    }
}
