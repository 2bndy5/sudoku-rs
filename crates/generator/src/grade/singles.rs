//! Hidden and naked singles.

use super::Deduction;
use crate::{Board, Cell, Coord};

/// For each unit, each value that only one cell of the unit can still hold.
pub(super) fn hidden_singles(board: &Board, units: &[Vec<Coord>]) -> Vec<Deduction> {
    let mut found = Vec::new();
    for unit in units {
        // Bit masks over values: seen in one cell's notes, in two or more,
        // and already placed in the unit.
        let (mut once, mut twice, mut placed) = (0u16, 0u16, 0u16);
        for &c in unit {
            match &board.grid[c.row][c.col] {
                Cell::Value(v) => placed |= 1 << v,
                Cell::Notes(notes) => {
                    let bits = notes.bits();
                    twice |= once & bits;
                    once |= bits;
                }
            }
        }
        let mut singles = once & !twice & !placed;
        while singles != 0 {
            let value = singles.trailing_zeros() as u8;
            singles &= singles - 1;
            let coord = *unit
                .iter()
                .find(|c| matches!(&board.grid[c.row][c.col], Cell::Notes(n) if n.contains(value)))
                .expect("a single's cell holds the value as a note");
            let d = Deduction::Place { coord, value };
            if !found.contains(&d) {
                found.push(d);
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
