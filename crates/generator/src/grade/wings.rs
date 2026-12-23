//! X-Wing and Y-Wing, reusing the solver's sweeps.

use super::Deduction;
use crate::{
    Board, Cell, Coord, Strategy,
    solve::{XWing, YWing},
};

/// Run a candidate-eliminating sweep on a copy of `board` and report what it
/// removed, as one deduction.
fn by_sweep(board: &Board, sweep: fn(&mut Board) -> bool) -> Vec<Deduction> {
    let mut after = board.clone();
    if !sweep(&mut after) {
        return vec![];
    }
    let mut pairs = Vec::new();
    for (row, (before_cells, after_cells)) in board.grid.iter().zip(&after.grid).enumerate() {
        for (col, (b, a)) in before_cells.iter().zip(after_cells).enumerate() {
            if let (Cell::Notes(b), Cell::Notes(a)) = (b, a) {
                pairs.extend(
                    b.iter()
                        .filter(|v| !a.contains(*v))
                        .map(|v| (Coord { row, col }, v)),
                );
            }
        }
    }
    if pairs.is_empty() {
        vec![]
    } else {
        vec![Deduction::Eliminate(pairs)]
    }
}

pub(super) fn x_wing(board: &Board) -> Vec<Deduction> {
    by_sweep(board, XWing::apply)
}

pub(super) fn y_wing(board: &Board) -> Vec<Deduction> {
    by_sweep(board, YWing::apply)
}
