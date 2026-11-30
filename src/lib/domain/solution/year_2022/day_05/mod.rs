//! Day 5, Supply Stacks: runs a list of crane moves over stacks of crates and
//! reads the top crate of each stack. Part one's crane moves crates one at a time,
//! reversing them; part two's moves them all at once, keeping their order.

mod input;
mod instruction;
mod stacks;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::year_2022::day_05::input::Input;
use crate::domain::solution::year_2022::day_05::stacks::Crane;

/// The starting stacks and the moves, parsed once.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// Copied fresh by each part, so neither sees the other's moves.
    input: Input,
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            input: input.as_ref().parse()?,
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        let mut stacks = self.input.stacks().to_owned();
        for instruction in self.input.instructions() {
            stacks.move_crates(*instruction, Crane::OneAtATime)?;
        }
        Ok(Answer::solved(stacks.top_crates()))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        let mut stacks = self.input.stacks().to_owned();
        for instruction in self.input.instructions() {
            stacks.move_crates(*instruction, Crane::AllAtOnce)?;
        }
        Ok(Answer::solved(stacks.top_crates()))
    }
}
