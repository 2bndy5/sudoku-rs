//! Create new games from player-chosen options.

use crate::game::Game;
use sudoku_gen::rand::{rng, seq::SliceRandom};
use sudoku_gen::{Board, BoardSize, Difficulty, IrregularMap, RegionKind};

/// Options picked on the "New game" screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NewGameOptions {
    /// Board size: 4, 6, 9, 12 or 16.
    pub size: u8,
    /// Jigsaw regions; ignored for sizes above 9.
    pub irregular: bool,
    pub difficulty: Difficulty,
}

impl Default for NewGameOptions {
    fn default() -> Self {
        Self {
            size: 9,
            irregular: false,
            difficulty: Difficulty::Easy,
        }
    }
}

/// The difficulty levels, easiest first.
pub const DIFFICULTIES: [Difficulty; 4] = [
    Difficulty::Easy,
    Difficulty::Medium,
    Difficulty::Hard,
    Difficulty::Expert,
];

/// Whether `opts` asks for jigsaw regions that will be used (only up to 9x9).
pub fn uses_jigsaw(opts: NewGameOptions) -> bool {
    opts.irregular && opts.size <= 9
}

/// Whether puzzles of `opts.difficulty` can be made for the chosen board.
pub fn is_supported(opts: NewGameOptions) -> bool {
    opts.difficulty
        .supported(&BoardSize::from(opts.size), uses_jigsaw(opts))
}

/// `opts` with its difficulty moved to the hardest level the board supports,
/// if the chosen level isn't supported.
pub fn clamp_difficulty(opts: NewGameOptions) -> NewGameOptions {
    if is_supported(opts) {
        return opts;
    }
    let difficulty = DIFFICULTIES
        .into_iter()
        .rfind(|&difficulty| is_supported(NewGameOptions { difficulty, ..opts }))
        .unwrap_or(Difficulty::Easy);
    NewGameOptions { difficulty, ..opts }
}

/// Generate a solution and puzzle for `opts`, retrying until it succeeds.
#[cfg(test)]
pub fn generate_game(opts: NewGameOptions) -> Game {
    loop {
        if let Some(game) = try_generate_game(opts) {
            return game;
        }
    }
}

/// Make one attempt at generating a game for `opts`.
///
/// Returns `None` when the attempt gave up: some jigsaw maps have no
/// solution (see `Board::generate()`), and some solutions don't yield a
/// puzzle of the chosen level (see `Difficulty::try_make_puzzle()`). Each
/// attempt uses a fresh map and solution. Callers on the UI thread can yield
/// between attempts.
///
/// Also returns `None` for an unsupported level; see [`is_supported`].
pub fn try_generate_game(opts: NewGameOptions) -> Option<Game> {
    if !is_supported(opts) {
        return None;
    }
    let size = BoardSize::from(opts.size);
    let max_cells = size.max_cells();
    let kind = if uses_jigsaw(opts) {
        RegionKind::Irregular {
            map: IrregularMap::generate(&size).ok()?,
        }
    } else {
        RegionKind::Regular
    };
    let mut solution = Board::new(&size, kind);
    if !solution.generate() {
        return None;
    }
    let puzzle = opts.difficulty.try_make_puzzle(&solution)?;
    Some(Game::from_puzzle(
        &puzzle,
        solution,
        opts.difficulty,
        region_hues(max_cells),
    ))
}

/// `count` hues evenly spaced over 360 degrees, in random order.
pub fn region_hues(count: u8) -> Vec<u16> {
    let step = 360 / count.max(1) as u16;
    let mut hues: Vec<u16> = (0..count as u16).map(|i| i * step).collect();
    hues.shuffle(&mut rng());
    hues
}

#[cfg(test)]
mod tests {
    use super::*;
    use sudoku_gen::Coord;

    #[test]
    fn clamp_difficulty_moves_to_hardest_supported() {
        let hardest = DIFFICULTIES
            .into_iter()
            .rfind(|d| d.supported(&BoardSize::X4, false))
            .unwrap();
        let opts = clamp_difficulty(NewGameOptions {
            size: 4,
            irregular: false,
            difficulty: Difficulty::Expert,
        });
        assert_eq!(opts.difficulty, hardest);
        assert_eq!((opts.size, opts.irregular), (4, false));
    }

    #[test]
    fn clamp_difficulty_keeps_supported_choice() {
        let opts = NewGameOptions {
            size: 9,
            irregular: false,
            difficulty: Difficulty::Hard,
        };
        assert_eq!(clamp_difficulty(opts), opts);
    }

    #[test]
    fn clamp_difficulty_ignores_jigsaw_above_9() {
        // jigsaw is ignored for 12x12, so its regular levels apply
        let opts = NewGameOptions {
            size: 12,
            irregular: true,
            difficulty: Difficulty::Hard,
        };
        assert_eq!(clamp_difficulty(opts).difficulty, Difficulty::Hard);
    }

    /// Every supported level and region kind for one board size yields a
    /// game whose givens match its solution. One test per size, so they run
    /// in parallel.
    fn assert_supported_games(size: u8) {
        // jigsaw regions are ignored above 9x9
        let kinds: &[bool] = if size <= 9 { &[false, true] } else { &[false] };
        for &irregular in kinds {
            for difficulty in DIFFICULTIES {
                let opts = NewGameOptions {
                    size,
                    irregular,
                    difficulty,
                };
                if !is_supported(opts) {
                    continue;
                }
                let g = generate_game(opts);
                assert_eq!(g.max_cells(), size);
                assert_eq!(g.region_hues.len(), size as usize);
                let mut blanks = 0;
                for row in 0..size as usize {
                    for col in 0..size as usize {
                        let cell = g.cells[row][col];
                        if cell.given {
                            assert_eq!(cell.value, g.solution_value(Coord { row, col }));
                        } else {
                            blanks += 1;
                        }
                    }
                }
                assert!(blanks > 0, "{opts:?} has no blanks");
            }
        }
    }

    #[test]
    fn generates_supported_4x4() {
        assert_supported_games(4);
    }

    #[test]
    fn generates_supported_6x6() {
        assert_supported_games(6);
    }

    #[test]
    fn generates_supported_9x9() {
        assert_supported_games(9);
    }

    #[test]
    fn generates_supported_12x12() {
        assert_supported_games(12);
    }

    #[test]
    fn generates_supported_16x16() {
        assert_supported_games(16);
    }

    #[test]
    fn irregular_only_up_to_9() {
        let opts = |size| NewGameOptions {
            size,
            irregular: true,
            difficulty: Difficulty::Easy,
        };
        assert!(matches!(
            generate_game(opts(9)).kind,
            RegionKind::Irregular { .. }
        ));
        assert_eq!(generate_game(opts(12)).kind, RegionKind::Regular);
    }

    /// Some jigsaw maps have no solution; generation must try a new map
    /// instead of retrying the same one forever.
    #[test]
    fn irregular_generation_terminates() {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for _ in 0..20 {
                for size in [4u8, 6, 9] {
                    generate_game(NewGameOptions {
                        size,
                        irregular: true,
                        difficulty: Difficulty::Easy,
                    });
                }
            }
            tx.send(()).unwrap();
        });
        rx.recv_timeout(std::time::Duration::from_secs(30))
            .expect("irregular generation did not finish in time");
    }

    #[test]
    fn single_attempt_succeeds_for_regular_boards() {
        for size in [4u8, 9, 16] {
            let g = try_generate_game(NewGameOptions {
                size,
                ..Default::default()
            });
            assert_eq!(g.map(|g| g.max_cells()), Some(size));
        }
    }

    #[test]
    fn single_jigsaw_attempts_eventually_succeed() {
        let opts = NewGameOptions {
            size: 9,
            irregular: true,
            difficulty: Difficulty::Easy,
        };
        let game = (0..200).find_map(|_| try_generate_game(opts));
        assert!(matches!(
            game.map(|g| g.kind),
            Some(RegionKind::Irregular { .. })
        ));
    }

    #[test]
    fn region_hues_are_distinct_and_spaced() {
        let mut hues = region_hues(9);
        hues.sort();
        assert_eq!(hues, vec![0, 40, 80, 120, 160, 200, 240, 280, 320]);
    }
}
