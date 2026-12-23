//! Hidden and naked singles.

use super::Deduction;
use crate::{Board, Cell, Coord};

/// For each unit, each value that only one cell of the unit can still hold.
pub(super) fn hidden_singles(board: &Board, units: &[Vec<Coord>]) -> Vec<Deduction> {
    let n = board.size.max_cells();
    let mut found = Vec::new();
    for unit in units {
        for value in 0..n {
            let mut only = None;
            let mut count = 0;
            for &c in unit {
                match &board.grid[c.row][c.col] {
                    Cell::Value(v) if *v == value => {
                        count = usize::MAX; // already placed in this unit
                        break;
                    }
                    Cell::Notes(notes) if notes.contains(value) => {
                        count += 1;
                        only = Some(c);
                    }
                    _ => {}
                }
            }
            if count == 1 {
                let d = Deduction::Place {
                    coord: only.unwrap(),
                    value,
                };
                if !found.contains(&d) {
                    found.push(d);
                }
            }
        }
    }
    found
}

/// Each cell with exactly one candidate left.
pub(super) fn naked_singles(board: &Board) -> Vec<Deduction> {
    let mut found = Vec::new();
    for (row, cells) in board.grid.iter().enumerate() {
        for (col, cell) in cells.iter().enumerate() {
            if let Cell::Notes(notes) = cell
                && notes.len() == 1
            {
                found.push(Deduction::Place {
                    coord: Coord { row, col },
                    value: notes.iter().next().unwrap(),
                });
            }
        }
    }
    found
}
