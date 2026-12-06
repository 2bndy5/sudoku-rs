use super::Strategy;
use crate::{Board, Cell, Coord, Difficulty};

pub struct YWing;

impl YWing {
    /// Get the 2 candidates of a cell that has exactly 2 candidates (a "bi-value" cell).
    fn bi_value(board: &Board, coord: Coord) -> Option<[u8; 2]> {
        let notes = board.grid[coord.row][coord.col].get_notes()?;
        if notes.len() != 2 {
            return None;
        }
        let mut it = notes.iter().copied();
        // safe to unwrap() because there are exactly 2 notes
        let (a, b) = (it.next().unwrap(), it.next().unwrap());
        Some(if a < b { [a, b] } else { [b, a] })
    }

    /// If `pincer` holds `shared` and one other candidate (not in `pivot`),
    /// then return that other candidate.
    fn pincer_candidate(pivot: [u8; 2], shared: u8, pincer: [u8; 2]) -> Option<u8> {
        let other = match pincer {
            [a, b] if a == shared => b,
            [a, b] if b == shared => a,
            _ => return None,
        };
        (!pivot.contains(&other)).then_some(other)
    }
}

impl Strategy for YWing {
    const DIFFICULTY_LEVEL: Difficulty = Difficulty::Expert;

    /// Eliminate candidates using the Y-Wing (AKA "XY-Wing") technique.
    ///
    /// Given a "pivot" cell with exactly 2 candidates (`X` and `Y`), look for 2 "pincer"
    /// cells that each see the pivot and have exactly 2 candidates: one with `X` and `Z`,
    /// the other with `Y` and `Z`. Whichever value the pivot takes, one of the pincers
    /// must be `Z`. Thus, `Z` can be removed from any cell that sees both pincers.
    fn apply(board: &mut Board) -> bool {
        let max_cells = board.size.max_cells() as usize;
        let bi_values: Vec<(Coord, [u8; 2])> = (0..max_cells)
            .flat_map(|row| (0..max_cells).map(move |col| Coord { row, col }))
            .filter_map(|coord| Some((coord, Self::bi_value(board, coord)?)))
            .collect();
        let mut any_changed = false;
        for &(pivot, [x, y]) in &bi_values {
            // pincers sharing candidate `x` or `y` with the pivot (paired with `z`)
            let mut x_pincers = Vec::new();
            let mut y_pincers = Vec::new();
            for &(pincer, candidates) in &bi_values {
                if !board.sees(pivot, pincer) {
                    continue;
                }
                if let Some(z) = Self::pincer_candidate([x, y], x, candidates) {
                    x_pincers.push((pincer, z));
                } else if let Some(z) = Self::pincer_candidate([x, y], y, candidates) {
                    y_pincers.push((pincer, z));
                }
            }
            for &(x_pincer, z) in &x_pincers {
                for &(y_pincer, _) in y_pincers.iter().filter(|(_, other)| *other == z) {
                    for row in 0..max_cells {
                        for col in 0..max_cells {
                            let coord = Coord { row, col };
                            if board.sees(coord, x_pincer)
                                && board.sees(coord, y_pincer)
                                && let Cell::Notes(notes) = &mut board.grid[row][col]
                                && notes.remove(&z)
                            {
                                any_changed = true;
                            }
                        }
                    }
                }
            }
        }
        any_changed
    }
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use super::{Strategy, YWing};
    use crate::{Board, Cell, Coord};

    fn set_notes(board: &mut Board, row: usize, col: usize, notes: &[u8]) {
        board.grid[row][col] = Cell::Notes(HashSet::from_iter(notes.iter().copied()));
    }

    fn has_note(board: &Board, row: usize, col: usize, candidate: u8) -> bool {
        board
            .get_cell(Coord { row, col })
            .and_then(|c| c.get_notes())
            .is_some_and(|n| n.contains(&candidate))
    }

    #[test]
    fn line_pincers() {
        let mut board = Board::default();
        set_notes(&mut board, 0, 0, &[1, 2]); // pivot
        set_notes(&mut board, 0, 5, &[1, 3]); // pincer sharing the pivot's row
        set_notes(&mut board, 5, 0, &[2, 3]); // pincer sharing the pivot's column
        assert!(YWing::apply(&mut board));
        // (5, 5) sees both pincers, so it cannot be 3
        assert!(!has_note(&board, 5, 5, 3));
        assert!(has_note(&board, 5, 5, 1));
        // the pincers keep their candidates
        assert!(has_note(&board, 0, 5, 3));
        assert!(has_note(&board, 5, 0, 3));
        // cells seeing only one pincer are untouched
        assert!(has_note(&board, 0, 8, 3));
        assert!(has_note(&board, 8, 0, 3));
        assert!(has_note(&board, 4, 4, 3));
        // nothing left to eliminate
        assert!(!YWing::apply(&mut board));
    }

    #[test]
    fn region_pincer() {
        let mut board = Board::default();
        set_notes(&mut board, 0, 0, &[1, 2]); // pivot
        set_notes(&mut board, 1, 2, &[1, 3]); // pincer sharing the pivot's region
        set_notes(&mut board, 0, 7, &[2, 3]); // pincer sharing the pivot's row
        assert!(YWing::apply(&mut board));
        // cells that see both pincers (row 1 of region 2, and row 0 of region 0)
        for (row, col) in [(1, 6), (1, 7), (1, 8), (0, 1), (0, 2)] {
            assert!(!has_note(&board, row, col, 3), "({row}, {col})");
        }
        // the pivot itself never held the candidate; others are untouched
        assert!(has_note(&board, 0, 4, 3));
        assert!(has_note(&board, 2, 0, 3));
    }

    #[test]
    fn no_wing() {
        let mut board = Board::default();
        set_notes(&mut board, 0, 0, &[1, 2]);
        set_notes(&mut board, 0, 5, &[1, 3]);
        // shares no candidate with the first pincer besides the pivot's
        set_notes(&mut board, 5, 0, &[2, 4]);
        assert!(!YWing::apply(&mut board));
    }
}
