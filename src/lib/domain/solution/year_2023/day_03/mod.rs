//! Gear Ratios: sum the numbers touching any symbol, then the ratios of every `*` touching exactly two numbers.
//!
//! Diagonals count as touching. Both parts check each number against the symbol cells.

mod schematic;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::year_2023::day_03::schematic::Schematic;

/// The engine schematic, searched for part numbers and gears.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// One character per cell, as the input draws it.
    schematic: Schematic,
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            schematic: input.as_ref().parse()?,
        })
    }

    /// A number is a part number if any symbol touches it.
    fn part_one(&self) -> anyhow::Result<Answer> {
        let symbols = self.schematic.symbols(schematic::is_symbol);
        let total: u32 = self
            .schematic
            .numbers()?
            .iter()
            .filter(|number| symbols.iter().any(|&cell| number.touches(cell)))
            .map(|number| number.value)
            .sum();
        Ok(Answer::solved(total.to_string()))
    }

    /// A `*` touching exactly two numbers is a gear; its ratio is their product.
    fn part_two(&self) -> anyhow::Result<Answer> {
        let numbers = self.schematic.numbers()?;
        let total: u64 = self
            .schematic
            .symbols(|c| c == '*')
            .into_iter()
            .filter_map(|star| {
                let touching: Vec<u64> = numbers
                    .iter()
                    .filter(|number| number.touches(star))
                    .map(|number| u64::from(number.value))
                    .collect();
                match touching.as_slice() {
                    [a, b] => Some(a.saturating_mul(*b)),
                    _ => None,
                }
            })
            .sum();
        Ok(Answer::solved(total.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The puzzle's example schematic.
    const EXAMPLE: &str = "\
467..114..
...*......
..35..633.
......#...
617*......
.....+.58.
..592.....
......755.
...$.*....
.664.598..";

    #[test]
    fn the_example_gives_4361_and_467835() {
        let puzzle = Puzzle::new(EXAMPLE).unwrap();
        assert_eq!(puzzle.part_one().unwrap().to_string(), "4361");
        assert_eq!(puzzle.part_two().unwrap().to_string(), "467835");
    }
}
