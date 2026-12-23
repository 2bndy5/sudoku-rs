//! The game model: player-facing cell state and number-first input rules.
//!
//! [`Board`] is only used for the solution and the region layout. Player
//! state lives in [`PlayerCell`]s because `Board::set_cell()` prunes peer notes
//! and `Board::clear_cell()` refills solver candidates; both would clobber
//! the player's own pencil marks.

use sudoku_gen::{Board, BoardSize, Cell, Coord, Difficulty, Notes, RegionKind};

/// An input selected before tapping cells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Input {
    /// A 0-indexed value.
    Number(u8),
    /// Clear a cell's value and notes.
    Erase,
}

/// The player-facing state of one cell.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PlayerCell {
    /// The 0-indexed value, if filled.
    pub value: Option<u8>,
    /// The player's pencil marks (only meaningful when `value` is `None`).
    pub notes: Notes,
    /// Part of the generated puzzle; cannot be changed.
    pub given: bool,
    /// The value differs from the solution.
    pub wrong: bool,
}

/// One undoable action: the state of every cell it changed, before the change.
///
/// Placing a value also clears that number from its peers' notes, so one
/// move can touch several cells.
#[derive(Clone, Debug)]
pub struct Move {
    pub changes: Vec<(Coord, PlayerCell)>,
}

/// What a tap did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TapOutcome {
    /// The cell changed (and a [`Move`] was recorded).
    Changed,
    /// The tap conflicts with the cell's content; the UI should shake it.
    Rejected,
    /// Nothing to do.
    Ignored,
}

/// A game in progress.
#[derive(Clone, Debug)]
pub struct Game {
    pub size: BoardSize,
    pub kind: RegionKind,
    pub cells: Vec<Vec<PlayerCell>>,
    pub solution: Board,
    pub difficulty: Difficulty,
    pub errors: u32,
    pub elapsed_secs: u64,
    /// Hue (degrees) per region index.
    pub region_hues: Vec<u16>,
    pub selected: Option<Input>,
    pub notes_mode: bool,
    pub history: Vec<Move>,
}

impl Game {
    /// Build a game from a generated `puzzle` and its `solution`.
    ///
    /// Solver candidates in the puzzle's empty cells are not copied.
    pub fn from_puzzle(
        puzzle: &Board,
        solution: Board,
        difficulty: Difficulty,
        region_hues: Vec<u16>,
    ) -> Self {
        let n = puzzle.size.max_cells() as usize;
        let cells = (0..n)
            .map(|row| {
                (0..n)
                    .map(|col| match puzzle.get_cell(Coord { row, col }) {
                        Some(Cell::Value(v)) => PlayerCell {
                            value: Some(*v),
                            given: true,
                            ..Default::default()
                        },
                        _ => PlayerCell::default(),
                    })
                    .collect()
            })
            .collect();
        Self {
            size: puzzle.size.clone(),
            kind: puzzle.kind.clone(),
            cells,
            solution,
            difficulty,
            errors: 0,
            elapsed_secs: 0,
            region_hues,
            selected: None,
            notes_mode: false,
            history: Vec::new(),
        }
    }

    pub fn max_cells(&self) -> u8 {
        self.size.max_cells()
    }

    /// Select an input; selecting the active input again deselects it.
    pub fn select(&mut self, input: Input) {
        self.selected = if self.selected == Some(input) {
            None
        } else {
            Some(input)
        };
    }

    pub fn toggle_notes(&mut self) {
        self.notes_mode = !self.notes_mode;
    }

    /// The solution's 0-indexed value at `coord`.
    pub fn solution_value(&self, coord: Coord) -> Option<u8> {
        self.solution.get_cell(coord).and_then(Cell::get_value)
    }

    /// Apply the selected input to the cell at `coord`.
    pub fn tap(&mut self, coord: Coord) -> TapOutcome {
        if self.is_solved() {
            return TapOutcome::Ignored;
        }
        let Some(input) = self.selected else {
            return TapOutcome::Ignored;
        };
        let n = self.max_cells() as usize;
        if coord.row >= n || coord.col >= n {
            return TapOutcome::Ignored;
        }
        let prev = self.cells[coord.row][coord.col];
        let mut next = prev;
        let mut placed = None;
        match (input, prev.value) {
            (Input::Erase, _) if prev.given => return TapOutcome::Rejected,
            (Input::Erase, _) => {
                if prev.value.is_none() && prev.notes.is_empty() {
                    return TapOutcome::Ignored;
                }
                next = PlayerCell::default();
            }
            (Input::Number(v), Some(current)) => {
                return if v == current {
                    TapOutcome::Ignored
                } else {
                    TapOutcome::Rejected
                };
            }
            (Input::Number(v), None) if self.notes_mode => {
                if !next.notes.insert(v) {
                    next.notes.remove(v);
                }
            }
            (Input::Number(v), None) => {
                placed = Some(v);
                next.value = Some(v);
                next.notes = Notes::new();
                next.wrong = self.solution_value(coord) != Some(v);
                if next.wrong {
                    self.errors += 1;
                }
            }
        }
        self.cells[coord.row][coord.col] = next;
        let mut changes = vec![(coord, prev)];
        if let Some(v) = placed {
            // The value rules out `v` in every cell that sees this one.
            for peer in self.peers(coord) {
                let cell = &mut self.cells[peer.row][peer.col];
                if cell.value.is_none() && cell.notes.contains(v) {
                    changes.push((peer, *cell));
                    cell.notes.remove(v);
                }
            }
        }
        self.history.push(Move { changes });
        if let Some(v) = placed
            && self.remaining(v) == 0
        {
            self.selected = self.next_unfinished(v).map(Input::Number);
        }
        TapOutcome::Changed
    }

    /// How many cells still need `v`: its places in the solution that don't
    /// hold it yet. Zero means the number is done.
    pub fn remaining(&self, v: u8) -> usize {
        let n = self.max_cells() as usize;
        (0..n * n)
            .map(|i| Coord {
                row: i / n,
                col: i % n,
            })
            .filter(|&c| {
                self.solution_value(c) == Some(v) && self.cells[c.row][c.col].value != Some(v)
            })
            .count()
    }

    /// The first number after `v` (wrapping around) that still has places
    /// left, or `None` when every number is done.
    fn next_unfinished(&self, v: u8) -> Option<u8> {
        let n = self.max_cells();
        (1..=n)
            .map(|step| (v + step) % n)
            .find(|&next| self.remaining(next) > 0)
    }

    /// Revert the last change. Returns `false` if there was nothing to undo
    /// (or the game is already solved).
    pub fn undo(&mut self) -> bool {
        if self.is_solved() {
            return false;
        }
        match self.history.pop() {
            Some(Move { changes }) => {
                for (coord, prev) in changes.into_iter().rev() {
                    self.cells[coord.row][coord.col] = prev;
                }
                true
            }
            None => false,
        }
    }

    /// The number whose cells and notes should be highlighted: the selected
    /// number, if any (Erase highlights nothing).
    pub fn highlighted(&self) -> Option<u8> {
        match self.selected {
            Some(Input::Number(v)) => Some(v),
            _ => None,
        }
    }

    /// Every other cell in the same row, column or region as `coord`.
    fn peers(&self, coord: Coord) -> Vec<Coord> {
        let n = self.max_cells() as usize;
        let mut peers = self.kind.siblings(&self.size, coord);
        for i in 0..n {
            peers.push(Coord {
                row: coord.row,
                col: i,
            });
            peers.push(Coord {
                row: i,
                col: coord.col,
            });
        }
        peers.retain(|&p| p != coord);
        peers.sort_by_key(|p| (p.row, p.col));
        peers.dedup();
        peers
    }

    /// Every cell holds its solution value.
    pub fn is_solved(&self) -> bool {
        self.cells.iter().enumerate().all(|(row, cells)| {
            cells.iter().enumerate().all(|(col, cell)| {
                cell.value.is_some() && cell.value == self.solution_value(Coord { row, col })
            })
        })
    }

    /// The region index of the cell at `coord`.
    pub fn region_of(&self, coord: Coord) -> u8 {
        self.kind.index(&self.size, coord).unwrap_or(0)
    }
}

/// The label shown for a 0-indexed `value` on a board of `max_cells`.
///
/// Boards up to 9x9 use 1-9; larger boards use hex digits starting at 0.
pub fn value_label(value: u8, max_cells: u8) -> String {
    if max_cells <= 9 {
        (value + 1).to_string()
    } else {
        format!("{value:X}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    const SOLUTION: &str = "1234341221434321";
    const BLANKS: [(usize, usize); 4] = [(0, 0), (1, 1), (2, 2), (3, 3)];

    fn c(row: usize, col: usize) -> Coord {
        Coord { row, col }
    }

    fn tiny() -> Game {
        let solution = Board::from_str(SOLUTION).unwrap();
        let mut puzzle = solution.clone();
        for (r, col) in BLANKS {
            puzzle.clear_cell(c(r, col));
        }
        Game::from_puzzle(&puzzle, solution, Difficulty::Easy, vec![0, 90, 180, 270])
    }

    fn cell(g: &Game, row: usize, col: usize) -> PlayerCell {
        g.cells[row][col]
    }

    #[test]
    fn value_label_small() {
        assert_eq!(value_label(0, 9), "1");
        assert_eq!(value_label(8, 9), "9");
        assert_eq!(value_label(3, 4), "4");
    }

    #[test]
    fn value_label_hex() {
        assert_eq!(value_label(0, 12), "0");
        assert_eq!(value_label(11, 12), "B");
        assert_eq!(value_label(15, 16), "F");
    }

    #[test]
    fn from_puzzle_marks_givens_and_no_notes() {
        let g = tiny();
        assert_eq!(g.max_cells(), 4);
        let given = cell(&g, 0, 1);
        assert!(given.given);
        assert_eq!(given.value, Some(1));
        let blank = cell(&g, 0, 0);
        assert!(!blank.given);
        assert_eq!(blank.value, None);
        assert!(blank.notes.is_empty());
    }

    #[test]
    fn select_toggles() {
        let mut g = tiny();
        g.select(Input::Number(2));
        assert_eq!(g.selected, Some(Input::Number(2)));
        g.select(Input::Number(2));
        assert_eq!(g.selected, None);
        g.select(Input::Erase);
        assert_eq!(g.selected, Some(Input::Erase));
        g.select(Input::Number(1));
        assert_eq!(g.selected, Some(Input::Number(1)));
    }

    #[test]
    fn tap_without_selection_is_ignored() {
        let mut g = tiny();
        assert_eq!(g.tap(c(0, 0)), TapOutcome::Ignored);
        assert!(g.history.is_empty());
    }

    #[test]
    fn tap_sets_value_on_empty_cell() {
        let mut g = tiny();
        g.select(Input::Number(0));
        assert_eq!(g.tap(c(0, 0)), TapOutcome::Changed);
        let p = cell(&g, 0, 0);
        assert_eq!(p.value, Some(0));
        assert!(!p.wrong);
        assert_eq!(g.errors, 0);
        assert_eq!(g.history.len(), 1);
    }

    #[test]
    fn placing_value_clears_cell_notes() {
        let mut g = tiny();
        g.toggle_notes();
        g.select(Input::Number(2));
        g.tap(c(0, 0));
        g.toggle_notes();
        g.select(Input::Number(0));
        g.tap(c(0, 0));
        assert!(cell(&g, 0, 0).notes.is_empty());
    }

    #[test]
    fn wrong_value_is_flagged_and_counted() {
        let mut g = tiny();
        g.select(Input::Number(1));
        assert_eq!(g.tap(c(0, 0)), TapOutcome::Changed);
        assert!(cell(&g, 0, 0).wrong);
        assert_eq!(g.errors, 1);
    }

    #[test]
    fn tap_filled_cell_with_other_number_rejects() {
        let mut g = tiny();
        g.select(Input::Number(0));
        g.tap(c(0, 0));
        let before = cell(&g, 0, 0);
        g.select(Input::Number(2));
        assert_eq!(g.tap(c(0, 0)), TapOutcome::Rejected);
        assert_eq!(cell(&g, 0, 0), before);
        assert_eq!(g.selected, Some(Input::Number(2)));
        // given cell (0,1) holds 1
        assert_eq!(g.tap(c(0, 1)), TapOutcome::Rejected);
        assert_eq!(g.history.len(), 1);
    }

    #[test]
    fn tap_filled_cell_with_same_number_is_ignored() {
        let mut g = tiny();
        g.select(Input::Number(1));
        assert_eq!(g.tap(c(0, 1)), TapOutcome::Ignored);
        assert_eq!(cell(&g, 0, 1).value, Some(1));
        assert!(g.history.is_empty());
    }

    #[test]
    fn notes_toggle_on_empty_cell() {
        let mut g = tiny();
        g.toggle_notes();
        assert!(g.notes_mode);
        g.select(Input::Number(2));
        assert_eq!(g.tap(c(0, 0)), TapOutcome::Changed);
        assert!(cell(&g, 0, 0).notes.contains(2));
        assert_eq!(g.tap(c(0, 0)), TapOutcome::Changed);
        assert!(!cell(&g, 0, 0).notes.contains(2));
        assert_eq!(cell(&g, 0, 0).value, None);
    }

    #[test]
    fn notes_on_filled_cell_with_same_number_is_ignored() {
        let mut g = tiny();
        g.toggle_notes();
        g.select(Input::Number(1));
        assert_eq!(g.tap(c(0, 1)), TapOutcome::Ignored);
    }

    #[test]
    fn notes_on_filled_cell_rejects() {
        let mut g = tiny();
        g.toggle_notes();
        g.select(Input::Number(2));
        assert_eq!(g.tap(c(0, 1)), TapOutcome::Rejected);
    }

    #[test]
    fn erase_clears_value_and_notes_but_not_givens() {
        let mut g = tiny();
        g.select(Input::Number(1));
        g.tap(c(0, 0));
        g.select(Input::Erase);
        assert_eq!(g.tap(c(0, 0)), TapOutcome::Changed);
        assert_eq!(cell(&g, 0, 0).value, None);
        assert!(!cell(&g, 0, 0).wrong);

        g.toggle_notes();
        g.select(Input::Number(3));
        g.tap(c(1, 1));
        g.toggle_notes();
        g.select(Input::Erase);
        assert_eq!(g.tap(c(1, 1)), TapOutcome::Changed);
        assert!(cell(&g, 1, 1).notes.is_empty());

        assert_eq!(g.tap(c(0, 1)), TapOutcome::Rejected);
        assert_eq!(g.tap(c(2, 2)), TapOutcome::Ignored);
    }

    #[test]
    fn undo_restores_previous_cell() {
        let mut g = tiny();
        assert!(!g.undo());

        let empty = cell(&g, 0, 0);
        g.select(Input::Number(1)); // wrong value
        g.tap(c(0, 0));
        let wrong = cell(&g, 0, 0);
        g.select(Input::Erase);
        g.tap(c(0, 0));
        g.toggle_notes();
        g.select(Input::Number(3));
        g.tap(c(0, 0));

        assert!(g.undo()); // note toggle
        assert_eq!(cell(&g, 0, 0), empty);
        assert!(g.undo()); // erase
        assert_eq!(cell(&g, 0, 0), wrong);
        assert!(g.undo()); // set
        assert_eq!(cell(&g, 0, 0), empty);
        assert!(!g.undo());
        assert_eq!(g.errors, 1, "errors count attempts and are not undone");
    }

    #[test]
    fn undo_ignores_mode_changes() {
        let mut g = tiny();
        g.select(Input::Number(0));
        g.tap(c(0, 0));
        g.toggle_notes();
        assert!(g.undo());
        assert_eq!(cell(&g, 0, 0).value, None);
        assert!(g.notes_mode);
    }

    #[test]
    fn no_moves_after_solved() {
        let mut g = tiny();
        assert!(!g.is_solved());
        for (r, col) in BLANKS {
            let v = g.solution.get_cell(c(r, col)).unwrap().get_value().unwrap();
            g.select(Input::Number(v));
            g.tap(c(r, col));
            g.select(Input::Number(v)); // deselect
        }
        assert!(g.is_solved());
        g.select(Input::Erase);
        assert_eq!(g.tap(c(0, 0)), TapOutcome::Ignored);
        assert!(!g.undo());
    }

    #[test]
    fn region_of_matches_board_kind() {
        let g = tiny();
        assert_eq!(g.region_of(c(0, 0)), 0);
        assert_eq!(g.region_of(c(0, 2)), 1);
        assert_eq!(g.region_of(c(3, 3)), 3);
    }

    #[test]
    fn remaining_counts_open_places() {
        let mut g = tiny();
        // Blanks need 1 at (0,0) and (3,3), 4 at (1,1) and (2,2).
        assert_eq!(g.remaining(0), 2);
        assert_eq!(g.remaining(1), 0);
        assert_eq!(g.remaining(3), 2);
        g.select(Input::Number(0));
        g.tap(c(0, 0));
        assert_eq!(g.remaining(0), 1);
        // A wrong value doesn't fill a place.
        g.select(Input::Number(3));
        g.tap(c(3, 3));
        assert_eq!(g.remaining(3), 2);
    }

    #[test]
    fn completing_a_number_selects_the_next_unfinished_one() {
        let mut g = tiny();
        g.select(Input::Number(0));
        g.tap(c(0, 0));
        assert_eq!(g.selected, Some(Input::Number(0)));
        g.tap(c(3, 3));
        // 1 and 2 (values 1, 2) are already done, so 3 (value 3) is next.
        assert_eq!(g.selected, Some(Input::Number(3)));
    }

    #[test]
    fn completing_a_number_wraps_to_the_lowest_unfinished_one() {
        let mut g = tiny();
        g.select(Input::Number(3));
        g.tap(c(1, 1));
        g.tap(c(2, 2));
        assert_eq!(g.selected, Some(Input::Number(0)));
    }

    #[test]
    fn completing_the_last_number_deselects() {
        let mut g = tiny();
        g.select(Input::Number(0));
        g.tap(c(0, 0));
        g.tap(c(3, 3));
        g.tap(c(1, 1));
        g.tap(c(2, 2));
        assert!(g.is_solved());
        assert_eq!(g.selected, None);
    }

    #[test]
    fn notes_never_complete_a_number() {
        let mut g = tiny();
        g.select(Input::Number(0));
        g.tap(c(0, 0));
        g.toggle_notes();
        g.tap(c(3, 3));
        assert_eq!(g.remaining(0), 1);
        assert_eq!(g.selected, Some(Input::Number(0)));
    }

    /// Place `v` at `coord` after pencil-marking `v` in `marked`.
    fn notes_then_place(g: &mut Game, marked: &[Coord], v: u8, coord: Coord) {
        g.toggle_notes();
        g.select(Input::Number(v));
        for &m in marked {
            g.tap(m);
        }
        g.toggle_notes();
        g.tap(coord);
    }

    #[test]
    fn placing_value_clears_that_note_from_peers() {
        // blanks: (0,0) (1,1) (2,2) (3,3); (0,0) and (1,1) share a region,
        // (2,2) and (3,3) share another; (0,0) and (3,3) share nothing.
        let mut g = tiny();
        notes_then_place(&mut g, &[c(1, 1), c(2, 2), c(3, 3)], 0, c(0, 0));
        assert!(!cell(&g, 1, 1).notes.contains(0), "same region");
        assert!(cell(&g, 2, 2).notes.contains(0), "not a peer");
        assert!(cell(&g, 3, 3).notes.contains(0), "not a peer");
    }

    #[test]
    fn placing_value_keeps_other_notes_of_peers() {
        let mut g = tiny();
        g.toggle_notes();
        g.select(Input::Number(2));
        g.tap(c(1, 1));
        g.toggle_notes();
        g.select(Input::Number(0));
        g.tap(c(0, 0));
        assert!(cell(&g, 1, 1).notes.contains(2));
    }

    #[test]
    fn placing_wrong_value_also_clears_peer_notes() {
        let mut g = tiny();
        notes_then_place(&mut g, &[c(1, 1)], 3, c(0, 0));
        assert!(cell(&g, 0, 0).wrong);
        assert!(!cell(&g, 1, 1).notes.contains(3));
    }

    #[test]
    fn undo_restores_cleared_peer_notes() {
        let mut g = tiny();
        notes_then_place(&mut g, &[c(1, 1)], 0, c(0, 0));
        let moves = g.history.len();
        assert!(g.undo());
        assert_eq!(g.history.len(), moves - 1, "one undo per tap");
        assert_eq!(cell(&g, 0, 0).value, None);
        assert!(cell(&g, 1, 1).notes.contains(0));
    }

    #[test]
    fn highlight_follows_selected_number() {
        let mut g = tiny();
        assert_eq!(g.highlighted(), None);
        g.select(Input::Number(2));
        assert_eq!(g.highlighted(), Some(2));
        g.toggle_notes();
        assert_eq!(g.highlighted(), Some(2));
        g.select(Input::Erase);
        assert_eq!(g.highlighted(), None);
        g.select(Input::Number(1));
        g.select(Input::Number(1));
        assert_eq!(g.highlighted(), None);
    }
}
