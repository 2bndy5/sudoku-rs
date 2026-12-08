use super::Strategy;
use crate::{Board, Difficulty, LineKind};

pub struct HiddenSingles;

impl Strategy for HiddenSingles {
    const DIFFICULTY_LEVEL: Difficulty = Difficulty::Easy;

    fn apply(board: &mut Board) -> bool {
        let mut any_changed = false;
        let max_cells = board.size.max_cells() as usize;
        for i in 0..max_cells {
            for line in [LineKind::Row(i), LineKind::Column(i)] {
                let positions = line.candidate_positions(board);
                for (candidate, mask) in positions.into_iter().enumerate() {
                    if mask.count_ones() == 1 {
                        let coord = line.coord(mask.trailing_zeros() as usize);
                        board.set_cell(coord, candidate as u8);
                        any_changed = true;
                    }
                }
            }
        }
        any_changed
    }
}
