//! Utilities for analyzing a single row or column
#![allow(dead_code)]

use crate::{Board, Cell, Coord, Notes};
use std::collections::{BTreeMap, HashMap, HashSet};

/// A kind of line in the Sudoku board: either a row or a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// A row at the given index.
    Row(usize),
    /// A column at the given index.
    Column(usize),
}

impl LineKind {
    /// Get the coordinate of the cell at `index` along this line.
    pub(crate) const fn coord(&self, index: usize) -> Coord {
        match self {
            LineKind::Row(row) => Coord {
                row: *row,
                col: index,
            },
            LineKind::Column(col) => Coord {
                row: index,
                col: *col,
            },
        }
    }

    /// For each candidate, get a bit mask of the positions (along this line)
    /// of the empty cells that contain the candidate.
    ///
    /// Bit `n` of `positions[candidate]` represents the cell at [`Self::coord(n)`].
    pub(crate) fn candidate_positions(&self, board: &Board) -> [u16; Notes::CAPACITY as usize] {
        let mut positions = [0; Notes::CAPACITY as usize];
        for index in 0..board.size.max_cells() as usize {
            let coord = self.coord(index);
            if let Cell::Notes(notes) = &board.grid[coord.row][coord.col] {
                for note in notes {
                    positions[note as usize] |= 1 << index;
                }
            }
        }
        positions
    }

    /// Find sets of `N` candidates that are confined to the same `N` cells (`N > 1`).
    ///
    /// Returns the shared candidates paired with a bit mask of the positions
    /// (along this line) of the cells that share them.
    pub(crate) fn shared_candidates(&self, board: &Board) -> Vec<(Notes, u16)> {
        let positions = self.candidate_positions(board);
        let mut shared: Vec<(Notes, u16)> = Vec::new();
        for (note, mask) in positions.iter().enumerate() {
            if mask.count_ones() < 2 || shared.iter().any(|(_, m)| m == mask) {
                continue;
            }
            let candidates: Notes = (note..positions.len())
                .filter(|&other| positions[other] == *mask)
                .map(|other| other as u8)
                .collect();
            // only keep if number of candidates matches the number of shared cells
            if candidates.len() == mask.count_ones() as usize {
                shared.push((candidates, *mask));
            }
        }
        shared
    }

    /// Get the coordinates (along this line) represented by a bit mask of positions.
    pub(crate) fn coords(&self, mask: u16) -> impl Iterator<Item = Coord> {
        Notes::from_bits(mask)
            .into_iter()
            .map(|i| self.coord(i as usize))
    }

    /// Create a map of candidates to the coordinates that contain them.
    ///
    /// Coordinates are specific to the instantiated line (`self`).
    pub fn map_notes_to_coords(&self, board: &Board) -> BTreeMap<u8, HashSet<Coord>> {
        self.candidate_positions(board)
            .into_iter()
            .enumerate()
            .filter(|(_, mask)| *mask != 0)
            .map(|(note, mask)| (note as u8, self.coords(mask).collect()))
            .collect()
    }

    /// Find cells that share the same candidates.
    ///
    /// Returns a map of shared candidates to the set of coordinates that share them.
    /// Coordinates are specific to the instantiated line (`self`).
    pub fn find_cells_with_shared_candidates(
        &self,
        board: &Board,
    ) -> HashMap<Vec<u8>, HashSet<Coord>> {
        self.shared_candidates(board)
            .into_iter()
            .map(|(candidates, mask)| (candidates.iter().collect(), self.coords(mask).collect()))
            .collect()
    }
}
