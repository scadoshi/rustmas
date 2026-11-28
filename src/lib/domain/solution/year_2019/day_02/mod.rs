//! Day 2, 1202 Program Alarm: runs an Intcode program of adds and multiplies. Part one runs it with noun 12 and verb 2; part two tries every noun and verb for the pair that leaves 19690720 at address 0.

use anyhow::{Context, anyhow};

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;

/// What part two wants left at address 0.
const TARGET: i64 = 19_690_720;

/// The gravity assist program.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// One integer per address, in order.
    program: Vec<i64>,
}

/// The value at `address`.
fn value(memory: &[i64], address: usize) -> anyhow::Result<i64> {
    memory
        .get(address)
        .copied()
        .with_context(|| format!("address {address} is past the end of the program"))
}

/// The address stored at `at`.
fn address(memory: &[i64], at: usize) -> anyhow::Result<usize> {
    let pointer = value(memory, at)?;
    usize::try_from(pointer)
        .with_context(|| format!("address {at} holds {pointer}, not an address"))
}

/// Runs `program` with `noun` and `verb` at addresses 1 and 2, four values to
/// an instruction, and returns what is left at address 0.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "i stays below the program's length, so i + 3 cannot overflow"
)]
fn run(program: &[i64], noun: i64, verb: i64) -> anyhow::Result<i64> {
    let mut memory = program.to_vec();
    *memory.get_mut(1).context("the program has no address 1")? = noun;
    *memory.get_mut(2).context("the program has no address 2")? = verb;
    for i in (0..memory.len()).step_by(4) {
        let opcode = value(&memory, i)?;
        if opcode == 99 {
            break;
        }
        let num1 = value(&memory, address(&memory, i + 1)?)?;
        let num2 = value(&memory, address(&memory, i + 2)?)?;
        let pos = address(&memory, i + 3)?;
        let result = match opcode {
            1 => num1.checked_add(num2).context("an add passes i64")?,
            2 => num1.checked_mul(num2).context("a multiply passes i64")?,
            3 | 4 => continue,
            other => return Err(anyhow!("invalid opcode {other} at address {i}")),
        };
        *memory
            .get_mut(pos)
            .with_context(|| format!("address {pos} is past the end of the program"))? = result;
    }
    value(&memory, 0)
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            program: input
                .as_ref()
                .trim()
                .split(',')
                .map(|x| x.trim().parse())
                .collect::<Result<_, _>>()?,
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(run(&self.program, 12, 2)?.to_string()))
    }

    /// `100 * noun + verb` for the first pair that gives [`TARGET`]. A pair that
    /// sends the program off the end of memory is not the answer.
    fn part_two(&self) -> anyhow::Result<Answer> {
        for noun in 0..=99 {
            for verb in 0..=99 {
                if run(&self.program, noun, verb).is_ok_and(|output| output == TARGET) {
                    let answer = noun
                        .checked_mul(100)
                        .and_then(|n| n.checked_add(verb))
                        .context("100 * noun + verb passes i64")?;
                    return Ok(Answer::solved(answer.to_string()));
                }
            }
        }
        Ok(Answer::None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The puzzle's first example: `1,9,10,3,2,3,11,0,99,30,40,50` ends with
    /// 3500 at address 0, run with its own noun and verb.
    #[test]
    fn the_example() {
        let program = [1, 9, 10, 3, 2, 3, 11, 0, 99, 30, 40, 50];
        assert_eq!(run(&program, 9, 10).unwrap(), 3500);
    }
}
