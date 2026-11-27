//! Rucksack Reorganization: sum the priorities of the item shared by each rucksack's halves, then of the badge shared by each group of three.

use anyhow::{Context, anyhow};

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;

/// The elves' rucksacks.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// One per non-blank line, in input order, so consecutive runs of three make
    /// a group. Each is only `a-z` and `A-Z` with an even length, checked when
    /// parsed.
    rucksacks: Vec<String>,
}

/// An item's priority: `a`-`z` are 1-26, `A`-`Z` are 27-52.
#[expect(
    clippy::arithmetic_side_effects,
    clippy::as_conversions,
    reason = "items are ASCII letters, checked when parsed, so each offset is under 26"
)]
fn priority(item: char) -> u32 {
    if item.is_ascii_uppercase() {
        item as u32 - 'A' as u32 + 27
    } else {
        item as u32 - 'a' as u32 + 1
    }
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        let rucksacks: Vec<String> = input
            .as_ref()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect();
        for rucksack in &rucksacks {
            if let Some(other) = rucksack.chars().find(|c| !c.is_ascii_alphabetic()) {
                return Err(anyhow!("expected only letters, read {other:?}"));
            }
            if !rucksack.len().is_multiple_of(2) {
                return Err(anyhow!(
                    "expected an even number of items so the compartments match, read {rucksack:?}"
                ));
            }
        }
        Ok(Self { rucksacks })
    }

    /// The one item type each elf packed in both compartments.
    fn part_one(&self) -> anyhow::Result<Answer> {
        let total = self
            .rucksacks
            .iter()
            .map(|rucksack| {
                let (left, right) = rucksack
                    .split_at_checked(rucksack.len() / 2)
                    .context("expected a rucksack to split in half")?;
                let common = left
                    .chars()
                    .find(|c| right.contains(*c))
                    .with_context(|| format!("no item is in both halves of {rucksack:?}"))?;
                Ok(priority(common))
            })
            .sum::<anyhow::Result<u32>>()?;
        Ok(Answer::solved(total.to_string()))
    }

    /// The one item type all three elves in a group carry: their badge.
    fn part_two(&self) -> anyhow::Result<Answer> {
        let (groups, leftover) = self.rucksacks.as_chunks::<3>();
        if !leftover.is_empty() {
            return Err(anyhow!("expected the elves to divide into groups of 3"));
        }
        let total = groups
            .iter()
            .map(|[first, second, third]| {
                let badge = first
                    .chars()
                    .find(|c| second.contains(*c) && third.contains(*c))
                    .context("no item is in all three rucksacks of a group")?;
                Ok(priority(badge))
            })
            .sum::<anyhow::Result<u32>>()?;
        Ok(Answer::solved(total.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
vJrwpWtwJgWrhcsFMMfFFhFp
jqHRNqRjqzjGDLGLrsFMfFZSrLrFZsSL
PmmdzqPrVvPwwTWBwg
wMqvLMZHhHMvwLHjbvcjnnSBnvTQFn
ttgJtRGJQctTZtZT
CrZsJsPPZsGzwwsLwLmpwMDw";

    #[test]
    fn the_example() {
        let puzzle = Puzzle::new(EXAMPLE).unwrap();
        assert_eq!(puzzle.part_one().unwrap(), Answer::solved("157"));
        assert_eq!(puzzle.part_two().unwrap(), Answer::solved("70"));
    }

    #[test]
    fn priority_runs_lowercase_then_uppercase() {
        assert_eq!(priority('a'), 1);
        assert_eq!(priority('z'), 26);
        assert_eq!(priority('A'), 27);
        assert_eq!(priority('Z'), 52);
    }

    #[test]
    fn non_letters_and_odd_lengths_are_rejected() {
        assert!(Puzzle::new("ab1c").is_err());
        assert!(Puzzle::new("abc").is_err());
    }
}
