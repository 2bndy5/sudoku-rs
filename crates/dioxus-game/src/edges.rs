//! Region boundary detection for drawing borders.

use crate::game::Game;
use sudoku_gen::Coord;

/// Which sides of a cell lie on a region boundary (or the board's edge).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Edges {
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
    pub left: bool,
}

/// Find the region boundaries around the cell at `coord`.
pub fn cell_edges(game: &Game, coord: Coord) -> Edges {
    let last = game.max_cells() as usize - 1;
    let region = game.region_of(coord);
    let differs = |row: usize, col: usize| game.region_of(Coord { row, col }) != region;
    let Coord { row, col } = coord;
    Edges {
        top: row == 0 || differs(row - 1, col),
        right: col == last || differs(row, col + 1),
        bottom: row == last || differs(row + 1, col),
        left: col == 0 || differs(row, col - 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::{NewGameOptions, generate_game};
    use sudoku_gen::{Board, BoardSize, Difficulty, IrregularMap, RegionKind};

    fn c(row: usize, col: usize) -> Coord {
        Coord { row, col }
    }

    #[test]
    fn edges_regular_9() {
        let g = generate_game(NewGameOptions {
            size: 9,
            irregular: false,
            difficulty: Difficulty::Easy,
        });
        let e = cell_edges(&g, c(0, 0));
        assert_eq!(
            e,
            Edges {
                top: true,
                right: false,
                bottom: false,
                left: true
            }
        );
        let e = cell_edges(&g, c(2, 2));
        assert!(e.right && e.bottom && !e.top && !e.left);
        let e = cell_edges(&g, c(4, 4));
        assert!(!e.top && !e.right && !e.bottom && !e.left);
        let e = cell_edges(&g, c(8, 8));
        assert!(e.right && e.bottom);
    }

    #[test]
    fn edges_follow_irregular_map() {
        let map = IrregularMap::new(vec![
            vec![0, 0, 0, 1],
            vec![0, 2, 1, 1],
            vec![2, 2, 3, 1],
            vec![2, 3, 3, 3],
        ])
        .unwrap();
        // Edges only depend on the region layout, so an empty board suffices.
        let board = Board::new(&BoardSize::X4, RegionKind::Irregular { map });
        let g = Game::from_puzzle(&board, board.clone(), Difficulty::Easy, vec![0; 4]);
        let e = cell_edges(&g, c(0, 2));
        assert!(e.right && e.bottom && e.top && !e.left);
        let e = cell_edges(&g, c(1, 2));
        assert!(e.left && e.top && e.bottom && !e.right);
    }
}
