//! The whole input: the crate drawing, a blank line, then the moves.

use std::str::FromStr;

use thiserror::Error;

use crate::domain::solution::year_2022::day_05::instruction::{Instruction, ParseInstructionError};
use crate::domain::solution::year_2022::day_05::stacks::{ParseStacksError, Stacks};

/// An input that won't split into a drawing and moves, or whose halves won't parse.
#[derive(Debug, Error)]
pub(super) enum ParseInputError {
    /// No blank line between the drawing and the moves.
    #[error("input malformed")]
    Malformed,
    #[error(transparent)]
    Stacks(#[from] ParseStacksError),
    #[error(transparent)]
    Instruction(#[from] ParseInstructionError),
}

/// The starting stacks and the moves to run on them, in order.
#[derive(Debug, Clone)]
pub(super) struct Input {
    /// The stacks before any move.
    stacks: Stacks,
    /// One per non-blank line after the drawing.
    instructions: Vec<Instruction>,
}

impl Input {
    /// The stacks before any move.
    pub(super) fn stacks(&self) -> &Stacks {
        &self.stacks
    }

    /// The moves, in input order.
    pub(super) fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }
}

impl FromStr for Input {
    type Err = ParseInputError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (stacks, instructions) = s.split_once("\n\n").ok_or(ParseInputError::Malformed)?;
        let stacks: Stacks = stacks.parse()?;
        let instructions = instructions
            .lines()
            .filter(|l| !l.is_empty())
            .map(Instruction::from_str)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            stacks,
            instructions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_STACKS: &str = "    [D]    \n[N] [C]    \n[Z] [M] [P]\n 1   2   3 ";
    const EXAMPLE_MOVES: [&str; 4] = [
        "move 1 from 2 to 1",
        "move 3 from 1 to 3",
        "move 2 from 2 to 1",
        "move 1 from 1 to 2",
    ];

    /// The whole example from the puzzle text, with and without a trailing newline.
    #[test]
    fn parses_example() {
        let body = format!("{EXAMPLE_STACKS}\n\n{}", EXAMPLE_MOVES.join("\n"));
        let expected_stacks: Stacks = EXAMPLE_STACKS.parse().unwrap();
        let expected_moves: Vec<Instruction> =
            EXAMPLE_MOVES.iter().map(|m| m.parse().unwrap()).collect();
        for input in [body.clone(), format!("{body}\n")] {
            let parsed: Input = input.parse().unwrap();
            assert_eq!(parsed.stacks, expected_stacks, "input = {input:?}");
            assert_eq!(parsed.instructions, expected_moves, "input = {input:?}");
        }
    }

    #[test]
    fn allows_no_moves() {
        let parsed: Input = format!("{EXAMPLE_STACKS}\n\n").parse().unwrap();
        assert_eq!(parsed.instructions, []);
    }

    #[test]
    fn requires_blank_line() {
        let cases = [
            String::new(),
            EXAMPLE_STACKS.to_owned(),
            format!("{EXAMPLE_STACKS}\n{}", EXAMPLE_MOVES.join("\n")),
        ];
        for input in cases {
            assert!(
                matches!(input.parse::<Input>(), Err(ParseInputError::Malformed)),
                "input = {input:?}"
            );
        }
    }

    #[test]
    fn rejects_empty_stacks() {
        let input = "\n\nmove 1 from 2 to 1";
        assert!(matches!(
            input.parse::<Input>(),
            Err(ParseInputError::Stacks(ParseStacksError::Empty))
        ));
    }

    #[test]
    fn rejects_bad_move() {
        let input = format!("{EXAMPLE_STACKS}\n\nmove 1 from 2 to 1\nshove 1 from 2 to 1");
        assert!(matches!(
            input.parse::<Input>(),
            Err(ParseInputError::Instruction(
                ParseInstructionError::Malformed
            ))
        ));
    }
}
