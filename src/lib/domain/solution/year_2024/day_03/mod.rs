//! Mull It Over: add up every `mul(a,b)` in the corrupted memory, then only those switched on by `do()` and `don't()`.
//!
//! A scanner walks the memory and picks out the three instructions.

mod instruction;

use anyhow::Context;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::year_2024::day_03::instruction::Instruction;

/// The computer's corrupted memory.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// The input untouched. No instruction contains a newline, so the lines need no splitting.
    memory: String,
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            memory: input.as_ref().to_owned(),
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        let total = instruction::instructions(&self.memory)
            .filter_map(|i| match i {
                Instruction::Mul(a, b) => Some(a.checked_mul(b)),
                _ => None,
            })
            .sum::<Option<u64>>()
            .context("a product passes u64")?;
        Ok(Answer::solved(total.to_string()))
    }

    /// `don't()` switches the multiplications off until the next `do()`.
    fn part_two(&self) -> anyhow::Result<Answer> {
        let mut total: u64 = 0;
        let mut enabled = true;
        for instruction in instruction::instructions(&self.memory) {
            match instruction {
                Instruction::Mul(a, b) if enabled => {
                    total = a
                        .checked_mul(b)
                        .and_then(|product| total.checked_add(product))
                        .context("the sum of the products passes u64")?;
                }
                Instruction::Mul(..) => {}
                Instruction::Do => enabled = true,
                Instruction::Dont => enabled = false,
            }
        }
        Ok(Answer::solved(total.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The puzzle's two examples: 161 with everything on, 48 with do/don't.
    #[test]
    fn the_examples() {
        let one =
            Puzzle::new("xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))")
                .unwrap();
        assert_eq!(one.part_one().unwrap().to_string(), "161");
        let two = Puzzle::new(
            "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))",
        )
        .unwrap();
        assert_eq!(two.part_two().unwrap().to_string(), "48");
    }
}
