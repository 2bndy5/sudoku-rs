//! Grading puzzles by the techniques a person needs, one step at a time.
//!
//! The traced solver always applies one deduction from the easiest technique
//! that has any, and records a [`Step`] for it. The resulting [`Trace`] tells
//! the hardest tier a puzzle needs, whether it needs a given tier at all, and
//! how many easy moves were open at each step.

mod intersections;
mod singles;
mod subsets;

use crate::{Board, BoardSize, Cell, Coord, Difficulty};

/// A solving technique, in solving order (easiest first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Technique {
    /// The only cell in a region that can hold a value.
    BoxHiddenSingle,
    /// The only cell in a row or column that can hold a value.
    LineHiddenSingle,
    /// A cell with only one candidate left.
    NakedSingle,
    /// Two cells in a unit with the same two candidates.
    NakedPair,
    /// A region's candidates for a value all lie on one line.
    Pointing,
    /// A line's candidates for a value all lie in one region.
    Claiming,
    /// Hidden pairs and triples.
    HiddenSet,
    /// X-Wing.
    XWing,
    /// Y-Wing.
    YWing,
}

impl Technique {
    /// Every technique, easiest first.
    pub const ALL: [Technique; 9] = [
        Technique::BoxHiddenSingle,
        Technique::LineHiddenSingle,
        Technique::NakedSingle,
        Technique::NakedPair,
        Technique::Pointing,
        Technique::Claiming,
        Technique::HiddenSet,
        Technique::XWing,
        Technique::YWing,
    ];

    /// The difficulty tier this technique belongs to.
    pub fn tier(self) -> Difficulty {
        match self {
            Technique::BoxHiddenSingle | Technique::LineHiddenSingle => Difficulty::Easy,
            Technique::NakedSingle | Technique::NakedPair | Technique::Pointing => {
                Difficulty::Medium
            }
            _ => Difficulty::Expert,
        }
    }

    /// Every deduction this technique can make on `board` right now.
    ///
    /// Each returned deduction changes the board.
    pub fn find(self, board: &Board) -> Vec<Deduction> {
        let n = board.size.max_cells() as usize;
        match self {
            Technique::BoxHiddenSingle => singles::hidden_singles(board, &units(board)[2 * n..]),
            Technique::LineHiddenSingle => singles::hidden_singles(board, &units(board)[..2 * n]),
            Technique::NakedSingle => singles::naked_singles(board),
            Technique::NakedPair => subsets::naked_pairs(board, &units(board)),
            Technique::Pointing => intersections::pointing(board, &units(board)[2 * n..]),
            _ => vec![],
        }
    }
}

/// One thing a technique can conclude.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deduction {
    /// Place `value` at `coord`.
    Place { coord: Coord, value: u8 },
    /// Remove each `(cell, candidate)` pair.
    Eliminate(Vec<(Coord, u8)>),
}

/// One step of a traced solve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// The technique applied at this step.
    pub technique: Technique,
    /// How many cells an Easy technique could fill at this step.
    pub easy_moves: usize,
    /// How many cells were empty before this step.
    pub empty_cells: usize,
}

/// The record of a traced solve.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trace {
    pub steps: Vec<Step>,
    /// Whether the solve filled every cell.
    pub solved: bool,
}

impl Trace {
    /// The hardest tier any step used.
    pub fn hardest(&self) -> Option<Difficulty> {
        self.steps.iter().map(|s| s.technique.tier()).max()
    }

    /// Whether solving needed `tier`: for Easy, that it was solved; otherwise
    /// that a step used a technique of that tier (nothing easier applied).
    pub fn needs(&self, tier: Difficulty) -> bool {
        match tier {
            Difficulty::Easy => self.solved,
            _ => self.steps.iter().any(|s| s.technique.tier() == tier),
        }
    }
}

/// The fewest Easy moves the flow rule asks for at each step of an Easy puzzle.
pub fn flow_threshold(size: &BoardSize) -> usize {
    match size {
        BoardSize::X4 | BoardSize::X6 => 2,
        BoardSize::X9 => 3,
        BoardSize::X12 => 4,
        BoardSize::X16 => 5,
    }
}

/// Solve `puzzle` like a person, recording every step.
///
/// Candidates are computed from the puzzle's values; any notes it carries are
/// ignored. Reports `solved: false` if no technique applies before the end.
pub fn grade(puzzle: &Board) -> Trace {
    match walk(puzzle, Difficulty::Expert, 0) {
        Ok(trace) | Err(trace) => trace,
    }
}

/// Like [`grade`], but gives up (returns `None`) as soon as the puzzle needs a
/// technique above `ceiling`, gets stuck, or a step has fewer than
/// `min(min_easy_moves, empty cells)` Easy moves.
pub fn grade_within(puzzle: &Board, ceiling: Difficulty, min_easy_moves: usize) -> Option<Trace> {
    walk(puzzle, ceiling, min_easy_moves).ok()
}

/// Rows, then columns, then regions; each unit lists its cells.
pub(crate) fn units(board: &Board) -> Vec<Vec<Coord>> {
    let n = board.size.max_cells() as usize;
    let mut units = Vec::with_capacity(3 * n);
    units.extend((0..n).map(|row| (0..n).map(|col| Coord { row, col }).collect()));
    units.extend((0..n).map(|col| (0..n).map(|row| Coord { row, col }).collect()));
    units.extend((0..n as u8).map(|i| board.kind.members(&board.size, i)));
    units
}

/// A copy of `puzzle` whose notes are computed from its values alone.
fn with_value_notes(puzzle: &Board) -> Board {
    let mut board = Board::new(&puzzle.size, puzzle.kind.clone());
    for (row, cells) in puzzle.grid.iter().enumerate() {
        for (col, cell) in cells.iter().enumerate() {
            if let Cell::Value(v) = cell {
                board.set_cell(Coord { row, col }, *v);
            }
        }
    }
    board
}

/// The traced solve. `Err` carries the trace so far when it gave up.
fn walk(puzzle: &Board, ceiling: Difficulty, min_easy_moves: usize) -> Result<Trace, Trace> {
    let mut board = with_value_notes(puzzle);
    let mut trace = Trace::default();
    loop {
        let empty_cells = board.grid.iter().flatten().filter(|c| c.is_notes()).count();
        if empty_cells == 0 {
            trace.solved = true;
            return Ok(trace);
        }
        if board.has_unsolvable_cells() {
            return Err(trace);
        }
        let mut easy: Vec<Coord> = Vec::new();
        for t in [Technique::BoxHiddenSingle, Technique::LineHiddenSingle] {
            for d in t.find(&board) {
                if let Deduction::Place { coord, .. } = d
                    && !easy.contains(&coord)
                {
                    easy.push(coord);
                }
            }
        }
        if easy.len() < min_easy_moves.min(empty_cells) {
            return Err(trace);
        }
        let next = Technique::ALL.iter().find_map(|&t| {
            if t.tier() > ceiling {
                return None;
            }
            t.find(&board).into_iter().next().map(|d| (t, d))
        });
        let Some((technique, deduction)) = next else {
            return Err(trace);
        };
        trace.steps.push(Step {
            technique,
            easy_moves: easy.len(),
            empty_cells,
        });
        match deduction {
            Deduction::Place { coord, value } => board.set_cell(coord, value),
            Deduction::Eliminate(pairs) => {
                for (coord, value) in pairs {
                    board.clear_note(coord, value);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    /// A 9×9 regular board holding only the given `(row, col, value)` cells.
    pub(crate) fn board_with(cells: &[(usize, usize, u8)]) -> Board {
        let mut b = Board::new(&BoardSize::X9, crate::RegionKind::Regular);
        for &(row, col, v) in cells {
            b.set_cell(Coord { row, col }, v);
        }
        b
    }

    const EASY: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    fn place(row: usize, col: usize, value: u8) -> Deduction {
        Deduction::Place {
            coord: Coord { row, col },
            value,
        }
    }

    #[test]
    fn box_hidden_single_found() {
        let b = board_with(&[(0, 4, 0), (2, 7, 0), (5, 0, 0), (7, 2, 0)]);
        assert!(
            Technique::BoxHiddenSingle
                .find(&b)
                .contains(&place(1, 1, 0))
        );
    }

    #[test]
    fn line_hidden_single_found() {
        let b = board_with(&[(1, 0, 4), (2, 3, 4), (3, 6, 4), (6, 8, 4)]);
        assert!(
            Technique::LineHiddenSingle
                .find(&b)
                .contains(&place(0, 7, 4))
        );
    }

    #[test]
    fn grade_solves_a_singles_puzzle() {
        let t = grade(&Board::from_str(EASY).unwrap());
        assert!(t.solved);
        assert_eq!(t.hardest(), Some(Difficulty::Easy));
    }

    #[test]
    fn grade_reports_stuck_on_empty_board() {
        let b = Board::new(&BoardSize::X9, crate::RegionKind::Regular);
        assert!(!grade(&b).solved);
        assert!(grade_within(&b, Difficulty::Expert, 0).is_none());
    }

    #[test]
    fn grade_within_enforces_flow() {
        let p = Board::from_str(EASY).unwrap();
        assert!(grade_within(&p, Difficulty::Easy, 82).is_none());
        assert!(grade_within(&p, Difficulty::Easy, 1).is_some());
    }

    fn notes(values: &[u8]) -> Cell {
        Cell::Notes(values.iter().copied().collect())
    }

    fn eliminates(found: &[Deduction], row: usize, col: usize, value: u8) -> bool {
        found.iter().any(|d| matches!(d, Deduction::Eliminate(pairs) if pairs.contains(&(Coord { row, col }, value))))
    }

    #[test]
    fn naked_single_found() {
        let mut b = Board::new(&BoardSize::X9, crate::RegionKind::Regular);
        b.grid[4][4] = notes(&[6]);
        assert!(Technique::NakedSingle.find(&b).contains(&place(4, 4, 6)));
    }

    #[test]
    fn naked_pair_eliminates() {
        let mut b = Board::new(&BoardSize::X9, crate::RegionKind::Regular);
        b.grid[2][0] = notes(&[1, 5]);
        b.grid[2][1] = notes(&[1, 5]);
        assert!(eliminates(&Technique::NakedPair.find(&b), 2, 5, 1));
    }

    #[test]
    fn pointing_eliminates() {
        let mut b = Board::new(&BoardSize::X9, crate::RegionKind::Regular);
        for row in 1..3 {
            for col in 0..3 {
                b.clear_note(Coord { row, col }, 3);
            }
        }
        assert!(eliminates(&Technique::Pointing.find(&b), 0, 5, 3));
    }

    #[test]
    fn pointing_on_irregular_map() {
        let map = crate::IrregularMap::new(vec![
            vec![0, 0, 0, 1],
            vec![0, 2, 1, 1],
            vec![2, 2, 3, 1],
            vec![2, 3, 3, 3],
        ])
        .unwrap();
        let mut b = Board::new(&BoardSize::X4, crate::RegionKind::Irregular { map });
        b.clear_note(Coord { row: 1, col: 0 }, 2);
        assert!(eliminates(&Technique::Pointing.find(&b), 0, 3, 2));
    }

    #[test]
    fn naked_single_is_medium() {
        assert_eq!(Technique::NakedSingle.tier(), Difficulty::Medium);
    }

    #[test]
    fn flow_threshold_scales() {
        let got: Vec<usize> = [
            BoardSize::X4,
            BoardSize::X6,
            BoardSize::X9,
            BoardSize::X12,
            BoardSize::X16,
        ]
        .iter()
        .map(flow_threshold)
        .collect();
        assert_eq!(got, [2, 2, 3, 4, 5]);
    }
}
