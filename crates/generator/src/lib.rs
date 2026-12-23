#![allow(clippy::doc_lazy_continuation)]
#![doc = include_str!("../README.md")]
pub use rand;

mod cell;
pub use cell::{Cardinal, Cell, Coord, CoordWalker, Notes, NotesIter};

mod board;
pub use board::{Board, ParseError};
mod size;
pub use size::BoardSize;
mod region;
pub use region::{IrregularMap, IrregularMapError, RegionKind};
mod lines;
pub use lines::LineKind;

mod generate;
pub use generate::GENERATE_GUESS_BUDGET;
mod solve;
pub use solve::{Difficulty, Strategy};
mod grade;
pub use grade::{Deduction, Step, Technique, Trace, flow_threshold, grade, grade_within};
mod validate;
pub use validate::ValidationResults;
