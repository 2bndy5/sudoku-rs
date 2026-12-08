//! Benchmark solving well-known, very hard 9x9 puzzles.
use std::str::FromStr;

use criterion::{Criterion, criterion_group, criterion_main};
use sudoku_gen::Board;

const PUZZLES: [&str; 4] = [
    "1....7.9..3..2...8..96..5....53..9...1..8...26....4...3......1..4......7..7...3..",
    "1.......2.9.4...5...6...7...5.9.3.......7.......85..4.7.....6...3...9.8...2.....1",
    "8..........36......7..9.2...5...7.......457.....1...3...1....68..85...1..9....4..",
    "..1..4.......6.3.5...9.....8.....7.3.......285...7.6..3...8...6..92......4...1...",
];

fn solve(puzzle: &str) {
    let mut board = Board::from_str(puzzle).unwrap();
    assert!(board.solve());
}

fn criterion_benchmark(c: &mut Criterion) {
    for (i, puzzle) in PUZZLES.iter().enumerate() {
        c.bench_function(&format!("solve_hard_{}", i + 1), |b| {
            b.iter(|| solve(puzzle))
        });
    }
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
