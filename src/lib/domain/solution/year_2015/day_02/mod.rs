//! Day 2, I Was Told There Would Be No Math: totals the wrapping paper and ribbon for a list of box-shaped presents, one present per line. A single present that needs more than a `u32` holds is an error.

mod dimensions;

use anyhow::anyhow;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::common::parse;
use crate::domain::solution::year_2015::day_02::dimensions::Dimensions;

/// The list of presents, parsed.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// In input order, one per non-blank line.
    presents: Vec<Dimensions>,
}

/// What every present needs, added up.
///
/// # Errors
///
/// When a present's need passes [`u32::MAX`].
fn total(presents: &[Dimensions], need: fn(&Dimensions) -> Option<u32>) -> anyhow::Result<u32> {
    presents
        .iter()
        .map(need)
        .sum::<Option<u32>>()
        .ok_or_else(|| anyhow!("a present needs more than {}", u32::MAX))
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            presents: parse::lines(input.as_ref())?,
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        let paper = total(&self.presents, Dimensions::wrapping_paper_required)?;
        Ok(Answer::solved(paper.to_string()))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        let ribbon = total(&self.presents, Dimensions::ribbon_required)?;
        Ok(Answer::solved(ribbon.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_examples() {
        let puzzle = Puzzle::new("2x3x4\n1x1x10").unwrap();
        assert_eq!(puzzle.part_one().unwrap(), Answer::solved("101"));
        assert_eq!(puzzle.part_two().unwrap(), Answer::solved("48"));
    }

    /// One side alone needs ten billion square feet, past a `u32`.
    #[test]
    fn a_present_too_big_to_count_is_an_error() {
        let puzzle = Puzzle::new("100000x100000x100000").unwrap();
        assert!(puzzle.part_one().is_err());
        assert!(puzzle.part_two().is_err());
    }
}
