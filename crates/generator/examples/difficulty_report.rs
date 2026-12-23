//! Measure how reliably and quickly each board size reaches each difficulty.
//!
//! Run with `cargo run -p sudoku-gen --release --example difficulty_report`.
//! Optional arguments: the number of trials per combination (default 40),
//! then board sizes to measure (default: all).
//!
//! A trial succeeds if one of up to 3 fresh solutions yields a puzzle, as the
//! app retries. Unsupported combinations are measured too, so the table in
//! `Difficulty::supported()` can be re-derived. The time per trial includes making those solutions.

use std::time::{Duration, Instant};

use sudoku_gen::{
    Board, BoardSize, Coord, Difficulty, IrregularMap, RegionKind, flow_threshold, grade,
};

const LEVELS: [Difficulty; 4] = [
    Difficulty::Easy,
    Difficulty::Medium,
    Difficulty::Hard,
    Difficulty::Expert,
];
const SOLUTIONS_PER_TRIAL: usize = 3;

fn solution(size: &BoardSize, irregular: bool) -> Board {
    loop {
        let kind = if irregular {
            match IrregularMap::generate(size) {
                Ok(map) => RegionKind::Irregular { map },
                Err(_) => continue,
            }
        } else {
            RegionKind::Regular
        };
        let mut board = Board::new(size, kind);
        if board.generate() {
            return board;
        }
    }
}

fn percentile(sorted: &[Duration], p: f64) -> Duration {
    if sorted.is_empty() {
        return Duration::ZERO;
    }
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

fn main() {
    let mut args = std::env::args().skip(1);
    let trials: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(40);
    let sizes: Vec<u8> = {
        let given: Vec<u8> = args.filter_map(|a| a.parse().ok()).collect();
        if given.is_empty() {
            vec![4, 6, 9, 12, 16]
        } else {
            given
        }
    };
    println!("size  regions  level   success  median   p95      clues  min-easy-moves");
    for n in sizes {
        let size = BoardSize::from(n);
        for irregular in [false, true] {
            if irregular && n > 9 {
                continue;
            }
            for level in LEVELS {
                let mut times = Vec::new();
                let mut clues = Vec::new();
                let mut min_moves = usize::MAX;
                let mut successes = 0;
                for _ in 0..trials {
                    let start = Instant::now();
                    let puzzle = (0..SOLUTIONS_PER_TRIAL)
                        .find_map(|_| level.try_make_puzzle_ungated(&solution(&size, irregular)));
                    let elapsed = start.elapsed();
                    if let Some(puzzle) = puzzle {
                        successes += 1;
                        times.push(elapsed);
                        let m = n as usize;
                        clues.push(
                            (0..m * m)
                                .filter(|i| {
                                    puzzle
                                        .get_cell(Coord {
                                            row: i / m,
                                            col: i % m,
                                        })
                                        .is_some_and(|c| c.is_value())
                                })
                                .count(),
                        );
                        // Fewest open Easy moves while at least the flow
                        // threshold's worth of cells were still empty.
                        let threshold = flow_threshold(&size);
                        if let Some(moves) = grade(&puzzle)
                            .steps
                            .iter()
                            .filter(|s| s.empty_cells >= threshold)
                            .map(|s| s.easy_moves)
                            .min()
                        {
                            min_moves = min_moves.min(moves);
                        }
                    }
                }
                times.sort();
                clues.sort();
                println!(
                    "{n:>2}x{n:<2} {:<8} {:<7} {:>3}/{trials:<3}  {:>6.0}ms {:>6.0}ms  {:>5}  {}",
                    if irregular { "jigsaw" } else { "regular" },
                    level.as_str(),
                    successes,
                    percentile(&times, 0.5).as_secs_f64() * 1000.0,
                    percentile(&times, 0.95).as_secs_f64() * 1000.0,
                    clues.get(clues.len() / 2).copied().unwrap_or(0),
                    if min_moves == usize::MAX {
                        "-".to_string()
                    } else {
                        min_moves.to_string()
                    },
                );
            }
        }
    }
}
