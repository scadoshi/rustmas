//! Hydrothermal Venture: count the cells where two or more vent lines overlap, first with straight lines only and then with diagonals too.
//!
//! The straight-line grid is built once and cached; part two clones it and adds the diagonals.

mod cell_range;
mod floor;

use std::cell::OnceCell;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::common::grid::rectangle::Rectangle;
use crate::domain::solution::common::parse;
use crate::domain::solution::year_2021::day_05::cell_range::CellRange;

/// The vent lines, with the straight-line grid cached for both parts.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// One per non-blank line.
    ranges: Vec<CellRange>,
    /// The straight lines drawn once, shared by both parts.
    grid: OnceCell<Rectangle<u8>>,
}

impl Puzzle {
    /// The grid with only the straight ranges drawn, built on first use.
    fn straight_grid(&self) -> anyhow::Result<&Rectangle<u8>> {
        if let Some(grid) = self.grid.get() {
            return Ok(grid);
        }
        let mut grid = floor::empty(&self.ranges)?;
        floor::mark(&mut grid, self.ranges.iter().filter(|r| !r.is_diagonal()))?;
        Ok(self.grid.get_or_init(|| grid))
    }
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            ranges: parse::lines(input.as_ref())?,
            grid: OnceCell::new(),
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(
            floor::overlaps(self.straight_grid()?).to_string(),
        ))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        let mut grid = self.straight_grid()?.clone();
        floor::mark(&mut grid, self.ranges.iter().filter(|r| r.is_diagonal()))?;
        Ok(Answer::solved(floor::overlaps(&grid).to_string()))
    }
}
