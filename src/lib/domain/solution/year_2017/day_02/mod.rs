//! Day 2, Corruption Checksum: reduces each row of a spreadsheet to one number and sums them. Part one takes each row's largest minus smallest; part two finds the one pair in a row where one number divides the other and takes the quotient.

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;

/// The spreadsheet.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// One per line, numbers in the order the line lists them. A blank line inside the input is an empty row, which adds nothing.
    rows: Vec<Vec<u32>>,
}

/// The first quotient in `row` where one number divides another evenly, trying
/// every ordered pair, or `None` when no pair divides.
fn even_quotient(row: &[u32]) -> Option<u32> {
    for (i, &a) in row.iter().enumerate() {
        for (j, &b) in row.iter().enumerate() {
            if i != j && a.checked_rem(b) == Some(0) {
                return a.checked_div(b);
            }
        }
    }
    None
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            rows: input
                .as_ref()
                .trim()
                .lines()
                .map(|line| {
                    line.split_whitespace()
                        .map(|number| number.trim().parse::<u32>())
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    /// Each row's largest number minus its smallest.
    fn part_one(&self) -> anyhow::Result<Answer> {
        let checksum: u32 = self
            .rows
            .iter()
            .filter_map(|row| {
                let (Some(lo), Some(hi)) = (row.iter().min(), row.iter().max()) else {
                    return None;
                };
                Some(hi.abs_diff(*lo))
            })
            .sum();
        Ok(Answer::solved(checksum.to_string()))
    }

    /// The one pair in each row where one number divides the other evenly.
    fn part_two(&self) -> anyhow::Result<Answer> {
        let checksum: u32 = self.rows.iter().filter_map(|row| even_quotient(row)).sum();
        Ok(Answer::solved(checksum.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let puzzle = Puzzle::new("5 1 9 5\n7 5 3\n2 4 6 8").unwrap();
        assert_eq!(puzzle.part_one().unwrap(), Answer::solved("18"));
    }

    #[test]
    fn part_two_example() {
        let puzzle = Puzzle::new("5 9 2 8\n9 4 7 3\n3 8 6 5").unwrap();
        assert_eq!(puzzle.part_two().unwrap(), Answer::solved("9"));
    }
}
