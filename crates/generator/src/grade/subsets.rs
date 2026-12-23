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

/// Hidden pairs and triples: `k` values that only `k` cells of a unit can hold
/// leave those cells with only those values.
pub(super) fn hidden_sets(board: &Board, units: &[Vec<Coord>]) -> Vec<Deduction> {
    let n = board.size.max_cells();
    let mut found = Vec::new();
    for unit in units {
        // (value, bitmask of unit positions that can hold it), for unplaced values
        let mut spots: Vec<(u8, u32)> = Vec::new();
        for value in 0..n {
            let mut mask = 0u32;
            let mut placed = false;
            for (i, &c) in unit.iter().enumerate() {
                match &board.grid[c.row][c.col] {
                    Cell::Value(v) if *v == value => placed = true,
                    Cell::Notes(notes) if notes.contains(value) => mask |= 1 << i,
                    _ => {}
                }
            }
            if !placed && (2..=3).contains(&mask.count_ones()) {
                spots.push((value, mask));
            }
        }
        let mut sets: Vec<Vec<(u8, u32)>> = Vec::new();
        for i in 0..spots.len() {
            for j in i + 1..spots.len() {
                sets.push(vec![spots[i], spots[j]]);
                for k in j + 1..spots.len() {
                    sets.push(vec![spots[i], spots[j], spots[k]]);
                }
            }
        }
        for set in sets {
            let cells = set.iter().fold(0u32, |m, (_, mask)| m | mask);
            if cells.count_ones() as usize != set.len() {
                continue;
            }
            let values: Vec<u8> = set.iter().map(|(v, _)| *v).collect();
            let mut pairs = Vec::new();
            for (i, &c) in unit.iter().enumerate() {
                if cells & (1 << i) == 0 {
                    continue;
                }
                if let Some(notes) = notes_at(board, c) {
                    pairs.extend(notes.iter().filter(|v| !values.contains(v)).map(|v| (c, v)));
                }
            }
            if !pairs.is_empty() {
                found.push(Deduction::Eliminate(pairs));
            }
        }
    }
    found
}
