use std::str::FromStr;

#[cfg(feature = "clap")]
use clap::ValueEnum;
use rand::seq::SliceRandom;

use crate::{Board, BoardSize, Coord, RegionKind};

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
    /// Whether puzzles of this level can be made reliably and quickly for a
    /// board of this size, with regular boxes or jigsaw regions.
    ///
    /// Measured with the `difficulty_report` example (native release build,
    /// 40 trials each, up to 3 fresh solutions per trial): a combination is
    /// supported when at least 95% of trials succeed and the 95th percentile
    /// time is under 1 s. Small boards leave too little room for the harder
    /// techniques; Expert on 12x12 and 16x16 takes several seconds. Jigsaw
    /// regions are only offered up to 9x9.
    pub fn supported(self, size: &BoardSize, irregular: bool) -> bool {
        use Difficulty::*;
        match (size, irregular) {
            (BoardSize::X4, _) | (BoardSize::X6, false) => self == Easy,
            (BoardSize::X6, true) | (BoardSize::X9, _) => true,
            (BoardSize::X12 | BoardSize::X16, false) => self != Expert,
            (BoardSize::X12 | BoardSize::X16, true) => false,
        }
    }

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
    ///
    /// # Panics
    ///
    /// If this level is not [supported](Difficulty::supported) for the
    /// solution's board.
    pub fn make_puzzle(&self, solution: &Board) -> Board {
        let irregular = matches!(solution.kind, RegionKind::Irregular { .. });
        if !self.supported(&solution.size, irregular) {
            let n = solution.size.max_cells();
            let jigsaw = if irregular { " jigsaw" } else { "" };
            panic!("{} is not supported for {n}x{n}{jigsaw}", self.as_str());
        }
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
    /// Also returns `None` at once if this level is not
    /// [supported](Difficulty::supported) for the solution's board.
    pub fn try_make_puzzle(&self, solution: &Board) -> Option<Board> {
        let irregular = matches!(solution.kind, RegionKind::Irregular { .. });
        if !self.supported(&solution.size, irregular) {
            return None;
        }
        self.try_make_puzzle_ungated(solution)
    }

    /// [`Difficulty::try_make_puzzle()`] without the
    /// [supported](Difficulty::supported) check, for measuring combinations
    /// (see the `difficulty_report` example). Unsupported combinations may
    /// be slow or rarely succeed.
    #[doc(hidden)]
    pub fn try_make_puzzle_ungated(&self, solution: &Board) -> Option<Board> {
        let mut rng = rand::rng();
        for _ in 0..Self::DIG_ATTEMPTS {
            let mut puzzle = self.dig(solution.clone());
            for _ in 0..Self::REFINE_ROUNDS {
                if self.accepts(&puzzle) {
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
            if self.accepts(&puzzle) {
                return Some(puzzle);
            }
        }
        None
    }

    /// Whether a dug puzzle is this level: solved within this level's
    /// techniques (the ceiling) and needing at least one of its own (the
    /// floor).
    fn accepts(&self, puzzle: &Board) -> bool {
        let trace = crate::grade(puzzle);
        trace.solved && trace.hardest() <= Some(*self) && trace.needs(*self)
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

    /// Count solutions (up to `limit`) by backtracking on values only,
    /// independent of the grader: always guess in the cell with the fewest
    /// values left.
    fn count_solutions(board: &Board, limit: usize) -> usize {
        let n = board.size.max_cells() as usize;
        let mut grid: Vec<Vec<Option<u8>>> = board
            .grid
            .iter()
            .map(|r| r.iter().map(|c| c.get_value()).collect())
            .collect();
        let peers: Vec<Vec<Vec<Coord>>> = (0..n)
            .map(|row| {
                (0..n)
                    .map(|col| {
                        let c = Coord { row, col };
                        let mut p = board.kind.siblings(&board.size, c);
                        p.extend((0..n).map(|i| Coord { row, col: i }));
                        p.extend((0..n).map(|i| Coord { row: i, col }));
                        p.retain(|&q| q != c);
                        p
                    })
                    .collect()
            })
            .collect();
        fn rec(
            g: &mut Vec<Vec<Option<u8>>>,
            peers: &[Vec<Vec<Coord>>],
            n: usize,
            limit: usize,
        ) -> usize {
            // the empty cell with the fewest allowed values, as a bit mask
            let mut best: Option<(Coord, u32)> = None;
            for row in 0..n {
                for col in 0..n {
                    if g[row][col].is_some() {
                        continue;
                    }
                    let mut allowed = (1u32 << n) - 1;
                    for p in &peers[row][col] {
                        if let Some(v) = g[p.row][p.col] {
                            allowed &= !(1 << v);
                        }
                    }
                    if best.is_none_or(|(_, b)| allowed.count_ones() < b.count_ones()) {
                        best = Some((Coord { row, col }, allowed));
                    }
                }
            }
            let Some((c, mut allowed)) = best else {
                return 1;
            };
            let mut total = 0;
            while allowed != 0 {
                let v = allowed.trailing_zeros() as u8;
                allowed &= allowed - 1;
                g[c.row][c.col] = Some(v);
                total += rec(g, peers, n, limit - total);
                g[c.row][c.col] = None;
                if total >= limit {
                    break;
                }
            }
            total
        }
        rec(&mut grid, &peers, n, limit)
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

    #[test]
    fn hard_jigsaw_puzzle() {
        assert_puzzle(Difficulty::Hard, jigsaw);
    }

    #[test]
    fn expert_jigsaw_puzzle() {
        assert_puzzle(Difficulty::Expert, jigsaw);
    }

    #[test]
    fn accepts_checks_ceiling_and_floor() {
        // a Hard puzzle that also takes a Medium step
        let puzzle = loop {
            let p = Difficulty::Hard.make_puzzle(&solution(|| RegionKind::Regular));
            let trace = crate::grade(&p);
            if trace
                .steps
                .iter()
                .any(|s| s.technique.tier() == Difficulty::Medium)
            {
                break p;
            }
        };
        assert!(Difficulty::Hard.accepts(&puzzle));
        assert!(
            !Difficulty::Medium.accepts(&puzzle),
            "needs Hard: above Medium's ceiling"
        );
        assert!(
            !Difficulty::Expert.accepts(&puzzle),
            "needs no Y-Wing: below Expert's floor"
        );
    }

    /// Restates the table in [`Difficulty::supported()`], which comes from
    /// the `difficulty_report` example; it catches accidental edits, not a
    /// wrong measurement. Dioxus's `generates_every_supported_combination`
    /// samples every supported combination.
    #[test]
    fn supported_table_is_as_documented() {
        use Difficulty::*;
        let all = [Easy, Medium, Hard, Expert];
        let table: [(BoardSize, bool, &[Difficulty]); 10] = [
            (BoardSize::X4, false, &[Easy]),
            (BoardSize::X4, true, &[Easy]),
            (BoardSize::X6, false, &[Easy]),
            (BoardSize::X6, true, &all),
            (BoardSize::X9, false, &all),
            (BoardSize::X9, true, &all),
            (BoardSize::X12, false, &[Easy, Medium, Hard]),
            (BoardSize::X12, true, &[]),
            (BoardSize::X16, false, &[Easy, Medium, Hard]),
            (BoardSize::X16, true, &[]),
        ];
        for (size, irregular, levels) in table {
            for level in all {
                assert_eq!(
                    level.supported(&size, irregular),
                    levels.contains(&level),
                    "{level:?} on {size:?} (jigsaw: {irregular})"
                );
            }
        }
    }

    #[test]
    fn unsupported_is_refused() {
        let mut solution = Board::new(&BoardSize::X4, RegionKind::Regular);
        assert!(solution.generate());
        assert!(Difficulty::Expert.try_make_puzzle(&solution).is_none());
    }

    #[test]
    #[should_panic(expected = "Expert is not supported for 4x4")]
    fn make_puzzle_panics_on_unsupported() {
        let mut solution = Board::new(&BoardSize::X4, RegionKind::Regular);
        assert!(solution.generate());
        Difficulty::Expert.make_puzzle(&solution);
    }

    #[test]
    fn generation_stays_fast() {
        let mut combos: Vec<(BoardSize, Difficulty)> = [
            Difficulty::Easy,
            Difficulty::Medium,
            Difficulty::Hard,
            Difficulty::Expert,
        ]
        .into_iter()
        .filter(|d| d.supported(&BoardSize::X9, false))
        .map(|d| (BoardSize::X9, d))
        .collect();
        combos.push((BoardSize::X16, Difficulty::Easy));
        let start = std::time::Instant::now();
        for (size, difficulty) in combos {
            for _ in 0..3 {
                loop {
                    let mut solution = Board::new(&size, RegionKind::Regular);
                    if solution.generate() && difficulty.try_make_puzzle(&solution).is_some() {
                        break;
                    }
                }
            }
        }
        let elapsed = start.elapsed();
        assert!(elapsed.as_secs() < 20, "took {elapsed:?}");
    }

    /// The report tool must still be able to measure unsupported combinations.
    #[test]
    fn ungated_making_measures_unsupported() {
        // About 29% of 6x6 solutions yield one, so 60 tries all miss about
        // once in a billion runs.
        let mut made = false;
        for _ in 0..60 {
            let mut solution = Board::new(&BoardSize::X6, RegionKind::Regular);
            if !solution.generate() {
                continue;
            }
            assert!(Difficulty::Medium.try_make_puzzle(&solution).is_none());
            if let Some(p) = Difficulty::Medium.try_make_puzzle_ungated(&solution) {
                assert!(crate::grade(&p).needs(Difficulty::Medium));
                made = true;
                break;
            }
        }
        assert!(made, "6x6 Medium never succeeded ungated in 60 solutions");
    }
}
