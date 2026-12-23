use std::str::FromStr;

#[cfg(feature = "clap")]
use clap::ValueEnum;
use rand::seq::SliceRandom;

use crate::{Board, Coord};

/// The difficulty levels for a sudoku puzzle.
///
/// These levels are used to determine which solving strategies
/// must be applied to solve a puzzle.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "clap", derive(ValueEnum))]
pub enum Difficulty {
    #[default]
    Easy,
    Medium,
    Hard,
    Expert,
}

impl Difficulty {
    /// How many times [`Difficulty::try_make_puzzle()`] digs one solution
    /// (each time in a new random order) before giving up.
    pub const DIG_ATTEMPTS: usize = 4;

    /// After a dig misses this level's floor, how many times to put
    /// [`Difficulty::REFINE_CLUES`] clues back and dig again.
    pub const REFINE_ROUNDS: usize = 8;

    /// How many clues each refine round puts back.
    pub const REFINE_CLUES: usize = 4;

    /// Make a puzzle of this difficulty from a solved board, digging the same
    /// solution until it succeeds.
    ///
    /// Prefer [`Difficulty::try_make_puzzle()`] where giving up and trying a
    /// fresh solution is possible: some solutions take many attempts.
    pub fn make_puzzle(&self, solution: &Board) -> Board {
        loop {
            if let Some(puzzle) = self.try_make_puzzle(solution) {
                return puzzle;
            }
        }
    }

    /// Make a puzzle of this difficulty from a solved board.
    ///
    /// Cells are cleared in random order; a removal is kept only while the
    /// puzzle stays solvable without guessing using techniques up to this
    /// level (and, for Easy, keeps enough moves open at every step; see
    /// [`flow_threshold()`](fn@crate::flow_threshold)). The result must also
    /// need this level's own techniques. Returns `None` if
    /// [`Difficulty::DIG_ATTEMPTS`] attempts miss.
    pub fn try_make_puzzle(&self, solution: &Board) -> Option<Board> {
        let mut rng = rand::rng();
        for _ in 0..Self::DIG_ATTEMPTS {
            let mut puzzle = self.dig(solution.clone());
            for _ in 0..Self::REFINE_ROUNDS {
                if crate::grade(&puzzle).needs(*self) {
                    return Some(puzzle);
                }
                // Search near the bottom of the dig, where harder techniques
                // appear: put a few clues back and dig again in a new order.
                let max_cells = solution.size.max_cells() as usize;
                let mut empty: Vec<Coord> = (0..max_cells * max_cells)
                    .map(|i| Coord {
                        row: i / max_cells,
                        col: i % max_cells,
                    })
                    .filter(|&c| puzzle.get_cell(c).is_some_and(|c| c.is_notes()))
                    .collect();
                empty.shuffle(&mut rng);
                for &c in empty.iter().take(Self::REFINE_CLUES) {
                    if let Some(v) = solution.get_cell(c).and_then(|c| c.get_value()) {
                        puzzle.set_cell(c, v);
                    }
                }
                puzzle = self.dig(puzzle);
            }
            if crate::grade(&puzzle).needs(*self) {
                return Some(puzzle);
            }
        }
        None
    }

    /// Clear cells of `puzzle` (in random order) while it stays within this
    /// level's rules, until no more can be cleared.
    fn dig(&self, puzzle: Board) -> Board {
        let max_cells = puzzle.size.max_cells() as usize;
        let total_cells = max_cells.pow(2);
        let min_clues = (total_cells as f32 * 0.21) as usize;
        let min_easy_moves = match self {
            Difficulty::Easy => crate::flow_threshold(&puzzle.size),
            _ => 0,
        };
        let mut puzzle = puzzle;
        let mut clues: Vec<usize> = (0..total_cells)
            .filter(|&i| {
                let c = Coord {
                    row: i / max_cells,
                    col: i % max_cells,
                };
                puzzle.get_cell(c).is_some_and(|c| c.is_value())
            })
            .collect();
        let mut rng = rand::rng();
        let mut changed = true;
        while changed {
            changed = false;
            clues.shuffle(&mut rng);
            for cell_index in clues.clone() {
                if clues.len() <= min_clues {
                    break;
                }
                let coord = Coord {
                    row: cell_index / max_cells,
                    col: cell_index % max_cells,
                };
                let mut candidate = puzzle.clone();
                candidate.clear_cell(coord);
                if crate::grade_within(&candidate, *self, min_easy_moves).is_some() {
                    clues.retain(|v| *v != cell_index);
                    puzzle = candidate;
                    changed = true;
                }
            }
        }
        puzzle
    }

    pub fn as_str(&self) -> &str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Medium => "Medium",
            Difficulty::Hard => "Hard",
            Difficulty::Expert => "Expert",
        }
    }
}

impl FromStr for Difficulty {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "easy" => Ok(Difficulty::Easy),
            "medium" => Ok(Difficulty::Medium),
            "hard" => Ok(Difficulty::Hard),
            "expert" => Ok(Difficulty::Expert),
            _ => Ok(Difficulty::Easy),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{BoardSize, RegionKind};

    /// Count solutions (up to `limit`) with plain backtracking on values only.
    fn count_solutions(board: &Board, limit: usize) -> usize {
        let n = board.size.max_cells() as usize;
        let mut grid: Vec<Vec<Option<u8>>> = board
            .grid
            .iter()
            .map(|r| r.iter().map(|c| c.get_value()).collect())
            .collect();
        fn ok(board: &Board, g: &[Vec<Option<u8>>], c: Coord, v: u8) -> bool {
            if g[c.row].contains(&Some(v)) || g.iter().any(|row| row[c.col] == Some(v)) {
                return false;
            }
            for s in board.kind.siblings(&board.size, c) {
                if g[s.row][s.col] == Some(v) {
                    return false;
                }
            }
            true
        }
        fn rec(board: &Board, g: &mut Vec<Vec<Option<u8>>>, n: usize, limit: usize) -> usize {
            for row in 0..n {
                for col in 0..n {
                    if g[row][col].is_none() {
                        let mut total = 0;
                        for v in 0..n as u8 {
                            if ok(board, g, Coord { row, col }, v) {
                                g[row][col] = Some(v);
                                total += rec(board, g, n, limit - total);
                                g[row][col] = None;
                                if total >= limit {
                                    return total;
                                }
                            }
                        }
                        return total;
                    }
                }
            }
            1
        }
        rec(board, &mut grid, n, limit)
    }

    fn solution(kind: impl Fn() -> RegionKind) -> Board {
        loop {
            let mut solution = Board::new(&BoardSize::X9, kind());
            if solution.generate() {
                return solution;
            }
        }
    }

    fn jigsaw() -> RegionKind {
        RegionKind::Irregular {
            map: crate::IrregularMap::generate(&BoardSize::X9).unwrap(),
        }
    }

    fn assert_puzzle(difficulty: Difficulty, kind: impl Fn() -> RegionKind) {
        let solution = solution(kind);
        let puzzle = difficulty.make_puzzle(&solution);
        // `grade` computes notes from the values alone; the text format would
        // drop a jigsaw map, so the puzzle is used as is.
        let fresh = puzzle;
        assert_eq!(
            count_solutions(&fresh, 2),
            1,
            "puzzle must have a unique solution"
        );
        let trace = crate::grade(&fresh);
        assert!(trace.solved, "puzzle must be solvable without guessing");
        assert!(
            trace.hardest() <= Some(difficulty),
            "puzzle must not need techniques above {difficulty:?}"
        );
        assert!(trace.needs(difficulty), "puzzle must need {difficulty:?}");
        if difficulty == Difficulty::Easy {
            for step in &trace.steps {
                assert!(
                    step.easy_moves >= step.empty_cells.min(crate::flow_threshold(&BoardSize::X9)),
                    "Easy step with only {} moves ({} empty)",
                    step.easy_moves,
                    step.empty_cells
                );
            }
        }
    }

    #[test]
    fn easy_puzzle() {
        assert_puzzle(Difficulty::Easy, || RegionKind::Regular);
    }

    #[test]
    fn medium_puzzle() {
        assert_puzzle(Difficulty::Medium, || RegionKind::Regular);
    }

    #[test]
    fn hard_puzzle() {
        assert_puzzle(Difficulty::Hard, || RegionKind::Regular);
    }

    #[test]
    fn expert_puzzle() {
        assert_puzzle(Difficulty::Expert, || RegionKind::Regular);
    }

    #[test]
    fn easy_jigsaw_puzzle() {
        assert_puzzle(Difficulty::Easy, jigsaw);
    }

    #[test]
    fn medium_jigsaw_puzzle() {
        assert_puzzle(Difficulty::Medium, jigsaw);
    }
}
