//! A vent line from the input: two cells joined by a straight or 45-degree line.

use std::iter;
use std::num::ParseIntError;
use std::str::FromStr;

use anyhow::anyhow;
use thiserror::Error;

use crate::domain::solution::common::cell::Cell;

/// A line of input that isn't `x1,y1 -> x2,y2` with a straight or 45-degree angle.
#[derive(Debug, Error, PartialEq)]
pub(super) enum ParseCellRangeError {
    /// A coordinate that isn't a non-negative integer.
    #[error(transparent)]
    ParseInt(#[from] ParseIntError),
    /// No ` -> ` between the cells, or no `,` inside one.
    #[error("missing separator")]
    MissingSeparator,
    /// A diagonal whose column and row distances differ.
    #[error("bad angle; angle of diagonals must be 45 degrees")]
    BadAngle,
}

impl FromStr for CellRange {
    type Err = ParseCellRangeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (start, end) = s
            .split_once(" -> ")
            .ok_or(ParseCellRangeError::MissingSeparator)?;
        let (start_column, start_row) = start
            .split_once(',')
            .ok_or(ParseCellRangeError::MissingSeparator)?;
        let (end_column, end_row) = end
            .split_once(',')
            .ok_or(ParseCellRangeError::MissingSeparator)?;
        let start_column: usize = start_column.parse()?;
        let start_row: usize = start_row.parse()?;
        let end_column: usize = end_column.parse()?;
        let end_row: usize = end_row.parse()?;

        // this verifies the puzzle's promise that all angles of diagonal ranges are 45 degrees
        if start_column != end_column
            && start_row != end_row
            && start_row.abs_diff(end_row) != start_column.abs_diff(end_column)
        {
            return Err(ParseCellRangeError::BadAngle);
        }

        let start = Cell::new(start_column, start_row);
        let end = Cell::new(end_column, end_row);
        Ok(Self { start, end })
    }
}

/// A vent line from `start` to `end`, both ends included.
///
/// Parsing guarantees the line is horizontal, vertical or exactly 45 degrees, so
/// stepping one cell at a time lands on `end`.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct CellRange {
    /// The first cell, as written in the input.
    start: Cell,
    /// The last cell, as written in the input.
    end: Cell,
}

/// The step from `start` toward `end` along one axis: 1, 0 or -1.
fn step_of(start: usize, end: usize) -> isize {
    match start.cmp(&end) {
        std::cmp::Ordering::Less => 1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => -1,
    }
}

impl CellRange {
    /// The first cell.
    pub(super) fn start(&self) -> Cell {
        self.start
    }

    /// The last cell.
    pub(super) fn end(&self) -> Cell {
        self.end
    }

    /// Whether both the column and the row change along the line.
    pub(super) fn is_diagonal(&self) -> bool {
        self.start.column() != self.end.column() && self.start.row() != self.end.row()
    }

    /// Every cell on the line, from `start` to `end`.
    ///
    /// Yields one `Err` and stops if a step would leave the `usize` grid.
    pub(super) fn cells(&self) -> impl Iterator<Item = anyhow::Result<Cell>> {
        let column_step = step_of(self.start.column(), self.end.column());
        let row_step = step_of(self.start.row(), self.end.row());
        iter::successors(Some(Ok(self.start)), move |current| {
            let Ok(current) = current else {
                return None;
            };
            if *current == self.end {
                return None;
            }
            let Some(new_column) = current.column().checked_add_signed(column_step) else {
                return Some(Err(anyhow!("column step overflowed")));
            };
            let Some(new_row) = current.row().checked_add_signed(row_step) else {
                return Some(Err(anyhow!("row step overflowed")));
            };
            Some(Ok(Cell::new(new_column, new_row)))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let value = 0;
        let str = format!("{value},{value} -> {value},{value}");
        let cell = Cell::new(value, value);
        let range = CellRange {
            start: cell,
            end: cell,
        };
        assert_eq!(str.parse::<CellRange>().unwrap(), range, "input = {str:?}");
    }

    #[test]
    fn requires_separators() {
        let cases = ["0,0 0,0", "0 0 -> 0 0", " 0,0 -> 0 0", "0 0 -> 0,0"];
        for str in cases {
            assert_eq!(
                str.parse::<CellRange>().unwrap_err(),
                ParseCellRangeError::MissingSeparator,
                "input = {str:?}"
            );
        }
    }

    #[test]
    fn rejects_non_int() {
        let cases = [
            "foo,0 -> 0,0",
            "0,foo -> 0,0",
            "0,0 -> foo,0",
            "0,0 -> 0,foo",
        ];
        for str in cases {
            assert!(
                matches!(
                    str.parse::<CellRange>(),
                    Err(ParseCellRangeError::ParseInt(_))
                ),
                "input = {str:?}"
            );
        }
    }

    #[test]
    fn rejects_bad_angles() {
        let cases = ["0,0 -> 9,10", "0,0 -> 6,7"];
        for str in cases {
            assert_eq!(
                str.parse::<CellRange>().unwrap_err(),
                ParseCellRangeError::BadAngle,
                "input = {str:?}"
            );
        }
    }

    #[test]
    fn is_diagonal() {
        let not_diagonal = CellRange {
            start: Cell::new(1, 0),
            end: Cell::new(1, 1),
        };
        assert!(!not_diagonal.is_diagonal());
        let diagonal = CellRange {
            start: Cell::new(1, 0),
            end: Cell::new(0, 1),
        };
        assert!(diagonal.is_diagonal());
    }

    #[test]
    fn cells() {
        let range = CellRange {
            start: Cell::new(0, 0),
            end: Cell::new(3, 3),
        };
        assert_eq!(
            range.cells().collect::<Result<Vec<_>, _>>().unwrap(),
            vec![
                Cell::new(0, 0),
                Cell::new(1, 1),
                Cell::new(2, 2),
                Cell::new(3, 3),
            ]
        );
    }
}
