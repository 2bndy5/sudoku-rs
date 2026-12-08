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

/// Generate a solution and puzzle for `opts`.
pub fn generate_game(opts: NewGameOptions) -> Game {
    let size = BoardSize::from(opts.size);
    let max_cells = size.max_cells();
    let irregular = opts.irregular && max_cells <= 9;
    let solution = loop {
        // A jigsaw map may have no solution, so pick a fresh map on each attempt.
        let kind = if irregular {
            match IrregularMap::generate(&size) {
                Ok(map) => RegionKind::Irregular { map },
                Err(_) => continue,
            }
        } else {
            RegionKind::Regular
        };
        let mut board = Board::new(&size, kind);
        if board.generate() {
            break board;
        }
    };
    let puzzle = opts.difficulty.make_puzzle(&solution);
    Game::from_puzzle(&puzzle, solution, opts.difficulty, region_hues(max_cells))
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
    fn generates_every_size() {
        for size in [4u8, 6, 9, 12, 16] {
            let g = generate_game(NewGameOptions {
                size,
                irregular: false,
                difficulty: Difficulty::Easy,
            });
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
            assert!(blanks > 0, "size {size} has no blanks");
        }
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
    fn region_hues_are_distinct_and_spaced() {
        let mut hues = region_hues(9);
        hues.sort();
        assert_eq!(hues, vec![0, 40, 80, 120, 160, 200, 240, 280, 320]);
    }
}
