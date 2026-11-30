//! A Maze of Twisty Trampolines: count the jumps it takes to leave a list of offsets, where each jump changes the offset it left.
//!
//! Part one always adds one to that offset; part two subtracts one from an offset of three or more instead.

mod maze;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::common::parse;

/// The list of jump offsets.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// One offset per non-blank line, in input order.
    maze: Vec<i32>,
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            maze: parse::lines(input.as_ref())?,
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(
            maze::escape(self.maze.as_slice(), |_| 1)?.to_string(),
        ))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(
            maze::escape(self.maze.as_slice(), |j| if j > 2 { -1 } else { 1 })?.to_string(),
        ))
    }
}
