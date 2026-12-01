use anyhow::{Context, bail};

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;

const A: u8 = 65;
fn letter_int(c: char) -> anyhow::Result<u8> {
    let clamped: u8 = u8::try_from(c.to_ascii_uppercase())
        .ok()
        .and_then(|n| n.checked_sub(A))
        .and_then(|n| n.checked_add(1))
        .context("must be ascii")?;
    Ok(clamped)
}

fn solve(width: usize, input: &str) -> anyhow::Result<usize> {
    let mut map: u32 = 0;
    let offset = width.checked_sub(1).context("too narrow")?;
    for seed in input.chars().take(offset).map(letter_int) {
        let seed = seed?;
        map ^= 1 << seed;
    }
    let target = u32::try_from(width).context("too wide")?;
    for (i, (lo, hi)) in (input.chars().map(letter_int))
        .zip(input.chars().skip(offset).map(letter_int))
        .enumerate()
    {
        let (lo, hi) = (lo?, hi?);
        map ^= 1 << hi;
        if map.count_ones() == target {
            return i.checked_add(width).context("too wide");
        }
        map ^= 1 << lo;
    }
    bail!("solution not found");
}

#[derive(Debug)]
pub(crate) struct Puzzle {
    input: String,
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            input: input.as_ref().trim().to_owned(),
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(solve(4, &self.input)?.to_string()))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(solve(14, &self.input)?.to_string()))
    }
}
