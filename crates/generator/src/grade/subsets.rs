//! Naked and hidden subsets within a unit.

use super::Deduction;
use crate::{Board, Cell, Coord, Notes};

fn notes_at(board: &Board, c: Coord) -> Option<Notes> {
    match &board.grid[c.row][c.col] {
        Cell::Notes(notes) => Some(*notes),
        _ => None,
    }
}

/// Two cells of a unit with the same two candidates: those values leave the
/// unit's other cells.
pub(super) fn naked_pairs(board: &Board, units: &[Vec<Coord>]) -> Vec<Deduction> {
    let mut found = Vec::new();
    for unit in units {
        for (i, &a) in unit.iter().enumerate() {
            let Some(pair) = notes_at(board, a).filter(|n| n.len() == 2) else {
                continue;
            };
            for &b in &unit[i + 1..] {
                if notes_at(board, b) != Some(pair) {
                    continue;
                }
                let mut pairs = Vec::new();
                for &c in unit {
                    if c == a || c == b {
                        continue;
                    }
                    if let Some(notes) = notes_at(board, c) {
                        pairs.extend(pair.iter().filter(|v| notes.contains(*v)).map(|v| (c, v)));
                    }
                }
                if !pairs.is_empty() {
                    found.push(Deduction::Eliminate(pairs));
                }
            }
        }
    }
    found
}
