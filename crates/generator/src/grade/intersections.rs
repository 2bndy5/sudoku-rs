//! Interactions between a region and a line (pointing and claiming).

use super::Deduction;
use crate::{Board, Cell, Coord};

/// Cells of `unit` that still have `value` as a candidate, or `None` if the
/// unit already holds `value`.
pub(super) fn candidates(board: &Board, unit: &[Coord], value: u8) -> Option<Vec<Coord>> {
    let mut cells = Vec::new();
    for &c in unit {
        match &board.grid[c.row][c.col] {
            Cell::Value(v) if *v == value => return None,
            Cell::Notes(notes) if notes.contains(value) => cells.push(c),
            _ => {}
        }
    }
    Some(cells)
}

/// A region's candidates for a value all lie on one row or column: the value
/// leaves the rest of that line.
pub(super) fn pointing(board: &Board, regions: &[Vec<Coord>]) -> Vec<Deduction> {
    let n = board.size.max_cells() as usize;
    let mut found = Vec::new();
    for region in regions {
        for value in 0..n as u8 {
            let Some(cells) = candidates(board, region, value).filter(|c| c.len() >= 2) else {
                continue;
            };
            let line: Vec<Coord> = if cells.iter().all(|c| c.row == cells[0].row) {
                (0..n)
                    .map(|col| Coord {
                        row: cells[0].row,
                        col,
                    })
                    .collect()
            } else if cells.iter().all(|c| c.col == cells[0].col) {
                (0..n)
                    .map(|row| Coord {
                        row,
                        col: cells[0].col,
                    })
                    .collect()
            } else {
                continue;
            };
            let pairs: Vec<(Coord, u8)> = line
                .into_iter()
                .filter(|c| !region.contains(c))
                .filter(|c| matches!(&board.grid[c.row][c.col], Cell::Notes(notes) if notes.contains(value)))
                .map(|c| (c, value))
                .collect();
            if !pairs.is_empty() {
                found.push(Deduction::Eliminate(pairs));
            }
        }
    }
    found
}
