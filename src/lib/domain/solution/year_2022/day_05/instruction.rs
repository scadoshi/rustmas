//! One crane move: `move N from A to B`.

use std::num::ParseIntError;
use std::str::FromStr;

use thiserror::Error;

/// A line that isn't `move N from A to B` with non-negative numbers and stacks from 1.
#[derive(Debug, Error, PartialEq)]
pub(super) enum ParseInstructionError {
    /// A number that won't parse as a `usize`.
    #[error(transparent)]
    ParseInt(#[from] ParseIntError),
    /// A missing or misspelled `move`, `from` or `to`.
    #[error("instruction malformed")]
    Malformed,
    /// A source stack of 0; stacks are numbered from 1.
    #[error("from underflowed")]
    FromUnderflow,
    /// A destination stack of 0; stacks are numbered from 1.
    #[error("to underflowed")]
    ToUnderflow,
}

/// Move `quantity` crates from stack `from` to stack `to`.
///
/// The input numbers stacks from 1; both are stored 0-based, ready to index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Instruction {
    /// How many crates to move.
    quantity: usize,
    /// The source stack, 0-based.
    from: usize,
    /// The destination stack, 0-based.
    to: usize,
}

impl Instruction {
    /// How many crates to move.
    pub(super) fn quantity(&self) -> usize {
        self.quantity
    }

    /// The source stack, 0-based.
    pub(super) fn from(&self) -> usize {
        self.from
    }

    /// The destination stack, 0-based.
    pub(super) fn to(&self) -> usize {
        self.to
    }
}

impl FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(rest) = s.strip_prefix("move ")
            && let Some((quantity, rest)) = rest.split_once(" from ")
            && let Some((from, to)) = rest.split_once(" to ")
        {
            let quantity: usize = quantity.parse()?;
            let from: usize = from
                .parse::<usize>()?
                .checked_sub(1)
                .ok_or(ParseInstructionError::FromUnderflow)?;
            let to: usize = to
                .parse::<usize>()?
                .checked_sub(1)
                .ok_or(ParseInstructionError::ToUnderflow)?;
            return Ok(Self { quantity, from, to });
        }
        Err(ParseInstructionError::Malformed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four moves from the puzzle text, plus a multi-digit one. Stack
    /// numbers come out 0-based.
    #[test]
    fn parses_example_moves() {
        let cases = [
            ("move 1 from 2 to 1", (1, 1, 0)),
            ("move 3 from 1 to 3", (3, 0, 2)),
            ("move 2 from 2 to 1", (2, 1, 0)),
            ("move 1 from 1 to 2", (1, 0, 1)),
            ("move 12 from 10 to 9", (12, 9, 8)),
        ];
        for (input, (quantity, from, to)) in cases {
            let instruction: Instruction = input.parse().unwrap();
            assert_eq!(
                instruction,
                Instruction { quantity, from, to },
                "input = {input:?}"
            );
        }
    }

    #[test]
    fn rejects_wrong_or_missing_words() {
        let cases = [
            "",
            "1 from 2 to 1",
            "shove 1 from 2 to 1",
            "move 1 form 2 to 1",
            "move 1 from 2 onto 1",
            "move 1 from 2",
            "move 1 to 1",
            "move 1 to 2 from 1",
        ];
        for input in cases {
            assert_eq!(
                input.parse::<Instruction>().unwrap_err(),
                ParseInstructionError::Malformed,
                "input = {input:?}"
            );
        }
    }

    #[test]
    fn rejects_non_numbers() {
        let cases = [
            "move one from 2 to 1",
            "move 1 from two to 1",
            "move 1 from 2 to one",
            "move -1 from 2 to 1",
            "move 1 from 2 to 1 extra",
        ];
        for input in cases {
            assert!(
                matches!(
                    input.parse::<Instruction>(),
                    Err(ParseInstructionError::ParseInt(_))
                ),
                "input = {input:?}"
            );
        }
    }
}
