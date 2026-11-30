//! Inventory Management System: multiply the count of box ids with some letter exactly twice by those with some letter exactly three times, then find the two ids that differ by one letter.
//!
//! Part two drops one position at a time from every id and looks for two ids that then match.

use std::collections::{HashMap, HashSet};

use anyhow::anyhow;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;

/// The scanned box ids.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// Each only `a-z` and all the same length, checked when parsed.
    box_ids: Vec<String>,
}

/// How many times each letter appears in `line`, counted in one pass.
fn letter_counts(line: &str) -> HashMap<u8, usize> {
    let mut counts: HashMap<u8, usize> = HashMap::new();
    for letter in line.bytes() {
        let count = counts.entry(letter).or_default();
        *count = count.saturating_add(1);
    }
    counts
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        let box_ids: Vec<String> = input.as_ref().lines().map(str::to_owned).collect();
        let len = box_ids.first().map_or(0, String::len);
        for line in &box_ids {
            if let Some(other) = line.chars().find(|c| !c.is_ascii_lowercase()) {
                return Err(anyhow!("expected only lowercase letters, read {other:?}"));
            }
            if line.len() != len {
                return Err(anyhow!(
                    "expected every box id to be {len} letters, read {line:?}"
                ));
            }
        }
        Ok(Self { box_ids })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        let counts: Vec<HashMap<u8, usize>> = self
            .box_ids
            .iter()
            .map(|line| letter_counts(line))
            .collect();
        let doubles = counts
            .iter()
            .filter(|counts| counts.values().any(|&n| n == 2))
            .count();
        let triples = counts
            .iter()
            .filter(|counts| counts.values().any(|&n| n == 3))
            .count();
        let checksum = doubles
            .checked_mul(triples)
            .ok_or_else(|| anyhow!("the checksum passes usize"))?;
        Ok(Answer::solved(checksum.to_string()))
    }

    /// The letters two ids share when they differ in exactly one place.
    /// [`Answer::None`] when no two ids do.
    fn part_two(&self) -> anyhow::Result<Answer> {
        let len = self.box_ids.first().map_or(0, String::len);
        for i in 0..len {
            let mut seen: HashSet<(&str, &str)> = HashSet::new();
            for line in &self.box_ids {
                let (Some(head), Some(tail)) =
                    (line.get(..i), line.get(i..).and_then(|rest| rest.get(1..)))
                else {
                    return Err(anyhow!("box id {line:?} is shorter than the first"));
                };
                let halves = (head, tail);
                if !seen.insert(halves) {
                    return Ok(Answer::solved(format!("{}{}", halves.0, halves.1)));
                }
            }
        }
        Ok(Answer::None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let puzzle = Puzzle::new("abcdef\nbababc\nabbcde\nabcccd\naabcdd\nabcdee\nababab").unwrap();
        assert_eq!(puzzle.part_one().unwrap(), Answer::solved("12"));
    }

    #[test]
    fn part_two_example() {
        let puzzle = Puzzle::new("abcde\nfghij\nklmno\npqrst\nfguij\naxcye\nwvxyz").unwrap();
        assert_eq!(puzzle.part_two().unwrap(), Answer::solved("fgij"));
    }

    #[test]
    fn ids_that_never_differ_by_one_letter_have_no_answer() {
        let puzzle = Puzzle::new("abc\nxyz").unwrap();
        assert_eq!(puzzle.part_two().unwrap(), Answer::None);
    }

    /// Anything outside `a-z` would index past the letter counts.
    #[test]
    fn a_box_id_outside_lowercase_letters_is_rejected() {
        assert!(Puzzle::new("abc\naBc").is_err());
        assert!(Puzzle::new("abc\na\u{e9}").is_err());
    }

    /// Slicing a shorter line at a longer line's positions would panic.
    #[test]
    fn box_ids_of_different_lengths_are_rejected() {
        assert!(Puzzle::new("abcde\nab").is_err());
    }
}
