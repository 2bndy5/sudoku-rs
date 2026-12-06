use super::Strategy;
use crate::{Board, Cell, Coord, Difficulty};

pub struct XWing;

impl XWing {
    /// Apply the X-Wing technique in one orientation.
    ///
    /// If `rows` is `true`, then rows are the "base" lines and columns are the
    /// "cover" lines. Otherwise, the roles are swapped.
    fn apply_oriented(board: &mut Board, rows: bool) -> bool {
        let max_cells = board.size.max_cells() as usize;
        let coord = |base: usize, cover: usize| {
            if rows {
                Coord {
                    row: base,
                    col: cover,
                }
            } else {
                Coord {
                    row: cover,
                    col: base,
                }
            }
        };
        let mut any_changed = false;
        for candidate in 0..max_cells as u8 {
            // For each base line, find the cover positions where `candidate` is possible.
            // Only lines with exactly 2 positions can form an X-Wing.
            let mut pairs: Vec<(usize, [usize; 2])> = Vec::new();
            for base in 0..max_cells {
                let mut count = 0;
                let mut positions = [0; 2];
                for cover in 0..max_cells {
                    let c = coord(base, cover);
                    if board.grid[c.row][c.col]
                        .get_notes()
                        .is_some_and(|n| n.contains(&candidate))
                    {
                        if count < 2 {
                            positions[count] = cover;
                        }
                        count += 1;
                        if count > 2 {
                            break;
                        }
                    }
                }
                if count == 2 {
                    pairs.push((base, positions));
                }
            }

            for (i, (base_a, covers)) in pairs.iter().enumerate() {
                for (base_b, other_covers) in &pairs[i + 1..] {
                    if covers != other_covers {
                        continue;
                    }
                    // `candidate` must be in one of the 2 cover lines in each base line,
                    // so it can be removed from all other cells in the cover lines.
                    for cover in covers {
                        for base in 0..max_cells {
                            if base == *base_a || base == *base_b {
                                continue;
                            }
                            let c = coord(base, *cover);
                            if let Cell::Notes(notes) = &mut board.grid[c.row][c.col]
                                && notes.remove(&candidate)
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

impl Strategy for XWing {
    const DIFFICULTY_LEVEL: Difficulty = Difficulty::Hard;

    /// Eliminate candidates using the X-Wing technique.
    ///
    /// When a candidate is possible in exactly 2 cells of a row, and those cells
    /// share the same 2 columns as another row's only 2 cells for that candidate,
    /// then the candidate must occupy diagonally opposite corners of the
    /// rectangle formed by those 4 cells. Thus, the candidate can be removed
    /// from all other cells in those 2 columns.
    ///
    /// The same applies with the roles of rows and columns swapped.
    fn apply(board: &mut Board) -> bool {
        let by_rows = Self::apply_oriented(board, true);
        let by_cols = Self::apply_oriented(board, false);
        by_rows || by_cols
    }
}

#[cfg(test)]
mod test {
    use super::{Strategy, XWing};
    use crate::{Board, Coord};

    /// Restrict `candidate` within line `index` to only the given positions.
    fn confine(board: &mut Board, rows: bool, index: usize, keep: [usize; 2], candidate: u8) {
        for i in 0..board.size.max_cells() as usize {
            if !keep.contains(&i) {
                let coord = if rows {
                    Coord { row: index, col: i }
                } else {
                    Coord { row: i, col: index }
                };
                board.clear_note(coord, candidate);
            }
        }
    }

    fn has_note(board: &Board, row: usize, col: usize, candidate: u8) -> bool {
        board
            .get_cell(Coord { row, col })
            .and_then(|c| c.get_notes())
            .is_some_and(|n| n.contains(&candidate))
    }

    #[test]
    fn row_based() {
        let mut board = Board::default();
        // candidate 0 is only possible in columns 2 and 6 of rows 1 and 5
        confine(&mut board, true, 1, [2, 6], 0);
        confine(&mut board, true, 5, [2, 6], 0);
        assert!(XWing::apply(&mut board));
        for row in 0..9 {
            let in_wing = row == 1 || row == 5;
            assert_eq!(has_note(&board, row, 2, 0), in_wing, "row {row}, col 2");
            assert_eq!(has_note(&board, row, 6, 0), in_wing, "row {row}, col 6");
        }
        // other candidates and columns are untouched
        assert!(has_note(&board, 0, 2, 1));
        assert!(has_note(&board, 0, 3, 0));
        // nothing left to eliminate
        assert!(!XWing::apply(&mut board));
    }

    #[test]
    fn column_based() {
        let mut board = Board::default();
        // candidate 4 is only possible in rows 0 and 7 of columns 3 and 8
        confine(&mut board, false, 3, [0, 7], 4);
        confine(&mut board, false, 8, [0, 7], 4);
        assert!(XWing::apply(&mut board));
        for col in 0..9 {
            let in_wing = col == 3 || col == 8;
            assert_eq!(has_note(&board, 0, col, 4), in_wing, "row 0, col {col}");
            assert_eq!(has_note(&board, 7, col, 4), in_wing, "row 7, col {col}");
        }
        assert!(has_note(&board, 1, 0, 4));
    }

    #[test]
    fn no_wing() {
        let mut board = Board::default();
        // the two rows confine candidate 0 to different column pairs
        confine(&mut board, true, 1, [2, 6], 0);
        confine(&mut board, true, 5, [2, 7], 0);
        assert!(!XWing::apply(&mut board));
    }
}
