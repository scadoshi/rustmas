mod maze;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::common::parse::lines;

#[derive(Debug)]
pub(crate) struct Puzzle {
    maze: Vec<i32>,
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            maze: lines(input.as_ref())?,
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
