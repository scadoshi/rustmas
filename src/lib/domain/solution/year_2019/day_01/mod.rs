//! The Tyranny of the Rocket Equation: total the fuel each module needs by mass, then add fuel for the fuel.
//!
//! Part two repeats [`fuel_for`] until it gives zero.

use std::iter;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::common::parse;

/// The spacecraft's modules.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// Each module's mass, one per non-blank line.
    masses: Vec<u32>,
}

/// Fuel to lift `mass`: a third of it, less two, never negative.
fn fuel_for(mass: u32) -> u32 {
    (mass / 3).saturating_sub(2)
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            masses: parse::lines(input.as_ref())?,
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        let total: u32 = self.masses.iter().map(|&mass| fuel_for(mass)).sum();
        Ok(Answer::solved(total.to_string()))
    }

    /// Fuel has mass too, so each load needs fuel of its own until a load
    /// rounds to nothing.
    fn part_two(&self) -> anyhow::Result<Answer> {
        let total: u32 = self
            .masses
            .iter()
            .flat_map(|&mass| {
                iter::successors(Some(fuel_for(mass)), |&fuel| {
                    Some(fuel_for(fuel)).filter(|&next| next > 0)
                })
            })
            .sum();
        Ok(Answer::solved(total.to_string()))
    }
}
