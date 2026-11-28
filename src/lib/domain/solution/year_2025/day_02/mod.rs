//! Day 2, Gift Shop: sums the invalid product ids in each range. Part one calls an id invalid when its digits are one sequence written twice; part two when they are any sequence repeated two or more times.

use std::ops::RangeInclusive;

use anyhow::Context;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;

/// The ranges of product ids to check.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// In input order, both ends included.
    ranges: Vec<RangeInclusive<usize>>,
}

/// Whether `id`'s digits are one sequence written twice, like `6464`.
fn is_doubled(id: usize) -> bool {
    let id_str = id.to_string();
    id_str
        .split_at_checked(id_str.len() / 2)
        .is_some_and(|(left, right)| left == right)
}

/// Whether `id`'s digits are one sequence repeated at least twice, like
/// `123123123`.
fn is_repeated(id: usize) -> bool {
    let id_str = id.to_string();
    let bytes = id_str.as_bytes();
    (1..=bytes.len() / 2).any(|i| {
        let mut chunks = bytes.chunks(i);
        let first = chunks.next();
        chunks.all(|chunk| Some(chunk) == first)
    })
}

impl Puzzle {
    /// Every id in every range that `invalid` picks out, added up.
    fn sum_invalid(&self, invalid: fn(usize) -> bool) -> usize {
        self.ranges
            .iter()
            .map(|range| range.clone().filter(|&id| invalid(id)).sum::<usize>())
            .sum()
    }
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        let ranges = input
            .as_ref()
            .trim()
            .split(',')
            .map(|x| {
                let (num1, num2) = x
                    .split_once('-')
                    .with_context(|| format!("expected a range like `11-22`, read {x:?}"))?;
                Ok(num1.trim().parse()?..=num2.trim().parse()?)
            })
            .collect::<anyhow::Result<_>>()?;
        Ok(Self { ranges })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(self.sum_invalid(is_doubled).to_string()))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(self.sum_invalid(is_repeated).to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubled_and_repeated_ids() {
        assert!(is_doubled(6464));
        assert!(!is_doubled(101));
        assert!(is_repeated(123_123_123));
        assert!(is_repeated(1111));
        assert!(!is_repeated(1231));
    }
}
