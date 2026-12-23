//! Interactions between a region and a line (pointing and claiming).

use super::Deduction;
use crate::{Board, Cell, Coord};

/// For each value, the cells of `unit` that still have it as a candidate
/// (empty if the unit already holds the value), with the index each cell has
/// under `key`, ORed into a bit mask.
fn spread(board: &Board, unit: &[Coord], key: impl Fn(Coord) -> usize) -> Vec<(u32, usize)> {
    let n = board.size.max_cells() as usize;
    // (mask of keys, number of cells) per value
    let mut out = vec![(0u32, 0usize); n];
    let mut placed = 0u32;
    for &c in unit {
        match &board.grid[c.row][c.col] {
            Cell::Value(v) => placed |= 1 << v,
            Cell::Notes(notes) => {
                for v in notes.iter() {
                    out[v as usize].0 |= 1 << key(c);
                    out[v as usize].1 += 1;
                }
            }
        }
    }
    for (v, slot) in out.iter_mut().enumerate() {
        if placed & (1 << v) != 0 {
            *slot = (0, 0);
        }
    }
    out
}

/// Eliminate `value` from the cells of `target` that are not in `keep`.
fn eliminate(board: &Board, target: &[Coord], keep: &[Coord], value: u8) -> Option<Deduction> {
    let pairs: Vec<(Coord, u8)> = target
        .iter()
        .filter(|c| !keep.contains(c))
        .filter(
            |c| matches!(&board.grid[c.row][c.col], Cell::Notes(notes) if notes.contains(value)),
        )
        .map(|&c| (c, value))
        .collect();
    (!pairs.is_empty()).then_some(Deduction::Eliminate(pairs))
}

/// A region's candidates for a value all lie on one row or column: the value
/// leaves the rest of that line. `units` are all of the board's units, as
/// [`super::units`] orders them.
pub(super) fn pointing(board: &Board, units: &[Vec<Coord>]) -> Vec<Deduction> {
    let n = board.size.max_cells() as usize;
    let mut found = Vec::new();
    for region in &units[2 * n..] {
        let rows = spread(board, region, |c| c.row);
        let cols = spread(board, region, |c| c.col);
        for value in 0..n {
            let (row_mask, count) = rows[value];
            if count < 2 {
                continue;
            }
            let line = if row_mask.count_ones() == 1 {
                &units[row_mask.trailing_zeros() as usize]
            } else if cols[value].0.count_ones() == 1 {
                &units[n + cols[value].0.trailing_zeros() as usize]
            } else {
                continue;
            };
            found.extend(eliminate(board, line, region, value as u8));
        }
    }
    found
}

/// A line's candidates for a value all lie in one region: the value leaves the
/// rest of that region. `units` are all of the board's units, as
/// [`super::units`] orders them.
pub(super) fn claiming(board: &Board, units: &[Vec<Coord>]) -> Vec<Deduction> {
    let n = board.size.max_cells() as usize;
    let mut region_of = vec![vec![0usize; n]; n];
    for (i, region) in units[2 * n..].iter().enumerate() {
        for c in region {
            region_of[c.row][c.col] = i;
        }
    }
    let mut found = Vec::new();
    for line in &units[..2 * n] {
        let regions = spread(board, line, |c| region_of[c.row][c.col]);
        for (value, &(mask, count)) in regions.iter().enumerate() {
            if count < 2 || mask.count_ones() != 1 {
                continue;
            }
            let region = &units[2 * n + mask.trailing_zeros() as usize];
            found.extend(eliminate(board, region, line, value as u8));
        }
    }
    found
}
