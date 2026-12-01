use std::collections::HashMap;
use std::sync::OnceLock;

use anyhow::Context;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::common::parse;

#[derive(Debug)]
pub(crate) struct Puzzle {
    nums: Vec<u32>,
    by_count: OnceLock<Option<Vec<(u32, u32)>>>,
}

impl Puzzle {
    fn by_count(&self) -> Option<&[(u32, u32)]> {
        self.by_count
            .get_or_init(|| {
                let mut counts: Vec<(u32, u32)> = self
                    .nums
                    .iter()
                    .try_fold(HashMap::<u32, u32>::new(), |mut acc, n| {
                        let count = acc.entry(*n).or_default();
                        *count = count.checked_add(1)?;
                        Some(acc)
                    })?
                    .into_iter()
                    .collect();
                counts.sort_by_key(|(_, count)| *count);
                Some(counts)
            })
            .as_ref()
            .map(Vec::as_slice)
    }
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            nums: parse::lines(input.as_ref())?,
            by_count: OnceLock::new(),
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        let product: u32 = self
            .by_count()
            .context("a count overflowed")?
            .last_chunk::<3>()
            .context("top 3 not found")?
            .iter()
            .map(|(n, _)| *n)
            .try_fold(1, u32::checked_mul)
            .context("product overflowed")?;
        Ok(Answer::solved(product.to_string()))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        let product: u32 = self
            .by_count()
            .context("a count overflowed")?
            .first_chunk::<3>()
            .context("bottom 3 not found")?
            .iter()
            .map(|(n, _)| *n)
            .try_fold(1, u32::checked_mul)
            .context("product overflowed")?;
        Ok(Answer::solved(product.to_string()))
    }
}
