//! The stacks of crates, and the crane that moves them.

use std::str::FromStr;

use anyhow::{Context, bail};
use thiserror::Error;

use crate::domain::solution::year_2022::day_05::instruction::Instruction;

/// A drawing with no stacks in it.
#[derive(Debug, Error, PartialEq)]
pub(super) enum ParseStacksError {
    /// The drawing was empty.
    #[error("stacks string was empty")]
    Empty,
}

/* --- EXAMPLE ---
        [H]     [W] [B]
    [D] [B]     [L] [G] [N]
[P] [J] [T]     [M] [R] [D]
[V] [F] [V]     [F] [Z] [B]     [C]
[Z] [V] [S]     [G] [H] [C] [Q] [R]
[W] [W] [L] [J] [B] [V] [P] [B] [Z]
[D] [S] [M] [S] [Z] [W] [J] [T] [G]
[T] [L] [Z] [R] [C] [Q] [V] [P] [H]
 1   2   3   4   5   6   7   8   9
*/

/// How a crane carries the crates in one move.
#[derive(Debug, Clone, Copy)]
pub(super) enum Crane {
    /// The puzzle's 9000 model: one crate per trip, so the moved crates land reversed.
    OneAtATime,
    /// The puzzle's 9001 model: every crate in one trip, so they keep their order.
    AllAtOnce,
}

/// Each stack's crates, bottom first, so the top crate is last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Stacks(Vec<Vec<char>>);

/// Characters per stack in the drawing: `[X]` plus the space after it.
const COLUMN_WIDTH: usize = 4;

impl FromStr for Stacks {
    type Err = ParseStacksError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut stacks: Vec<Vec<char>> = Vec::new();
        // Bottom up, so each stack's top crate ends up last, where push and pop work.
        // The label line comes first and has a chunk for every stack, empty ones too,
        // so it sizes `stacks` before any crate is read.
        for line in s.lines().rev() {
            for (index, chunk) in line.as_bytes().chunks(COLUMN_WIDTH).enumerate() {
                if stacks.len() <= index {
                    stacks.resize_with(index.saturating_add(1), Vec::new);
                }
                if let [b'[', byte, b']', ..] = chunk
                    && let Some(stack) = stacks.get_mut(index)
                {
                    stack.push(char::from(*byte));
                }
            }
        }
        if stacks.is_empty() {
            return Err(ParseStacksError::Empty);
        }
        Ok(Self(stacks))
    }
}

impl Stacks {
    /// Runs one move with `crane`.
    ///
    /// # Errors
    ///
    /// Either stack doesn't exist, or `from` holds fewer crates than the move
    /// takes. A failed move leaves every stack unchanged.
    pub(super) fn move_crates(
        &mut self,
        instruction: Instruction,
        crane: Crane,
    ) -> anyhow::Result<()> {
        // Checked before anything moves, so a bad `to` leaves the stacks untouched.
        if self.0.get(instruction.to()).is_none() {
            bail!("to not found");
        }
        let from = self
            .0
            .get_mut(instruction.from())
            .context("from not found")?;
        let drain_from = from
            .len()
            .checked_sub(instruction.quantity())
            .context("can't take more than a stack has")?;
        let mut crates: Vec<char> = from.drain(drain_from..).collect();
        let to = self.0.get_mut(instruction.to()).context("to not found")?;
        if matches!(crane, Crane::OneAtATime) {
            crates.reverse();
        }
        to.extend(crates);
        Ok(())
    }

    /// The top crate of each stack, left to right, skipping empty stacks.
    pub(super) fn top_crates(&self) -> String {
        self.0.iter().filter_map(|s| s.last()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The drawing from the puzzle text, each stack listed bottom to top.
    #[test]
    fn parses_example() {
        let with_trailing_spaces = "    [D]    \n[N] [C]    \n[Z] [M] [P]\n 1   2   3 ";
        let without_trailing_spaces = "    [D]\n[N] [C]\n[Z] [M] [P]\n 1   2   3";
        let expected = vec![vec!['Z', 'N'], vec!['M', 'C', 'D'], vec!['P']];
        for input in [with_trailing_spaces, without_trailing_spaces] {
            let stacks: Stacks = input.parse().unwrap();
            assert_eq!(stacks.0, expected, "input = {input:?}");
        }
    }

    #[test]
    fn rejects_empty() {
        assert_eq!("".parse::<Stacks>().unwrap_err(), ParseStacksError::Empty);
    }

    const EXAMPLE: &str = "    [D]    \n[N] [C]    \n[Z] [M] [P]\n 1   2   3 ";

    fn instruction(line: &str) -> Instruction {
        line.parse().unwrap()
    }

    /// Runs `lines` from the example drawing, in order.
    fn run(lines: &[&str], crane: fn() -> Crane) -> Stacks {
        let mut stacks: Stacks = EXAMPLE.parse().unwrap();
        for line in lines {
            stacks.move_crates(instruction(line), crane()).unwrap();
        }
        stacks
    }

    const EXAMPLE_MOVES: [&str; 4] = [
        "move 1 from 2 to 1",
        "move 3 from 1 to 3",
        "move 2 from 2 to 1",
        "move 1 from 1 to 2",
    ];

    /// The whole example with the one-at-a-time crane; the tops read `CMZ`.
    #[test]
    fn example_one_at_a_time() {
        let stacks = run(&EXAMPLE_MOVES, || Crane::OneAtATime);
        assert_eq!(
            stacks.0,
            vec![vec!['C'], vec!['M'], vec!['P', 'D', 'N', 'Z']]
        );
    }

    /// The whole example with the all-at-once crane; the tops read `MCD`.
    #[test]
    fn example_all_at_once() {
        let stacks = run(&EXAMPLE_MOVES, || Crane::AllAtOnce);
        assert_eq!(
            stacks.0,
            vec![vec!['M'], vec!['C'], vec!['P', 'Z', 'N', 'D']]
        );
    }

    #[test]
    fn one_at_a_time_reverses_the_moved_crates() {
        let stacks = run(&["move 3 from 2 to 3"], || Crane::OneAtATime);
        assert_eq!(
            stacks.0,
            vec![vec!['Z', 'N'], vec![], vec!['P', 'D', 'C', 'M']]
        );
    }

    #[test]
    fn all_at_once_keeps_the_moved_crates_in_order() {
        let stacks = run(&["move 3 from 2 to 3"], || Crane::AllAtOnce);
        assert_eq!(
            stacks.0,
            vec![vec!['Z', 'N'], vec![], vec!['P', 'M', 'C', 'D']]
        );
    }

    #[test]
    fn moving_zero_changes_nothing() {
        let stacks = run(&["move 0 from 1 to 2"], || Crane::OneAtATime);
        assert_eq!(stacks, EXAMPLE.parse().unwrap());
    }

    /// A bad move errors and leaves every stack as it was.
    #[test]
    fn bad_moves_error_without_changing_stacks() {
        let cases = [
            "move 3 from 1 to 2",
            "move 1 from 4 to 1",
            "move 1 from 1 to 4",
            "move 3 from 2 to 9",
        ];
        for line in cases {
            for crane in [Crane::OneAtATime, Crane::AllAtOnce] {
                let mut stacks: Stacks = EXAMPLE.parse().unwrap();
                assert!(
                    stacks.move_crates(instruction(line), crane).is_err(),
                    "{line:?}"
                );
                assert_eq!(
                    stacks,
                    EXAMPLE.parse().unwrap(),
                    "{line:?} changed the stacks"
                );
            }
        }
    }
}
