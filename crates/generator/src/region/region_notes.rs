use crate::{
    Board, Notes,
    cell::{Cell, Coord},
};

/// The candidates of all empty cells in a single region.
pub struct RegionNotes {
    /// The coordinates of the region's cells.
    members: Vec<Coord>,

    /// For each candidate, a bit mask of the region's cells that contain it.
    ///
    /// Bit `n` of `positions[candidate]` represents `members[n]`.
    positions: [u16; Notes::CAPACITY as usize],
}

/// A returned type to differentiate between Row or Column locked candidates.
pub enum LockedCandidate {
    Row(u8, usize),
    Column(u8, usize),
}

impl RegionNotes {
    /// Scan the empty cells of the region at the given `index`.
    pub fn scan(board: &Board, index: u8) -> Self {
        let members = board.kind.members(&board.size, index);
        let mut positions = [0; Notes::CAPACITY as usize];
        for (i, coord) in members.iter().enumerate() {
            if let Cell::Notes(notes) = &board.grid[coord.row][coord.col] {
                for note in notes {
                    positions[note as usize] |= 1 << i;
                }
            }
        }
        Self { members, positions }
    }

    /// Get the coordinates of the region's cells represented by a bit mask.
    fn coords(&self, mask: u16) -> impl Iterator<Item = Coord> + '_ {
        Notes::from_bits(mask)
            .into_iter()
            .map(|i| self.members[i as usize])
    }

    /// Forget about the given `candidate`.
    pub fn remove_candidate(&mut self, candidate: u8) {
        self.positions[candidate as usize] = 0;
    }

    /// Find candidates that are possible in only 1 cell of the region.
    pub fn find_singles(&self) -> Vec<(Coord, u8)> {
        self.positions
            .iter()
            .enumerate()
            .filter(|(_, mask)| mask.count_ones() == 1)
            .map(|(value, mask)| (self.members[mask.trailing_zeros() as usize], value as u8))
            .collect()
    }

    pub fn find_locked_candidates(&self) -> Vec<LockedCandidate> {
        let mut pairs = Vec::new();
        // If candidates are sequestered to the same row or column,
        // then we have a pointed pair (AKA "locked candidate").
        for (value, mask) in self.positions.iter().enumerate() {
            let mut coords = self.coords(*mask);
            let Some(first) = coords.next() else {
                continue; // candidate is not possible in this region
            };
            let (mut common_row, mut common_col) = (Some(first.row), Some(first.col));
            for coord in coords {
                if common_row.is_some_and(|v| v != coord.row) {
                    common_row = None;
                }
                if common_col.is_some_and(|v| v != coord.col) {
                    common_col = None;
                }
            }
            if let Some(r) = common_row {
                pairs.push(LockedCandidate::Row(value as u8, r));
            }
            if let Some(c) = common_col {
                pairs.push(LockedCandidate::Column(value as u8, c));
            }
        }
        // let the caller remove notes in other regions that are "pointed" by these pairs.
        pairs
    }
}
