//! Crossed Wires: find the crossing of two wires nearest the shared origin, by Manhattan distance and then by combined steps.
//!
//! Each wire is walked into a map of every point it touches, and the points both maps hold are the crossings.

mod wire;

use anyhow::anyhow;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::year_2019::day_03::wire::Wire;

/// The two wires on the panel.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// The first line of the input.
    first: Wire,
    /// The second line. Any lines after it are ignored.
    second: Wire,
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        let mut wires = input.as_ref().lines().map(str::parse::<Wire>);
        let (Some(first), Some(second)) = (wires.next(), wires.next()) else {
            return Err(anyhow!("expected two wires, one per line"));
        };
        Ok(Self {
            first: first?,
            second: second?,
        })
    }

    /// The crossing nearest the origin, as the elf walks.
    fn part_one(&self) -> anyhow::Result<Answer> {
        match self
            .first
            .crossings(&self.second)
            .map(|(point, ..)| point.distance_from_origin())
            .min()
        {
            Some(distance) => Ok(Answer::solved(distance.to_string())),
            None => Ok(Answer::None),
        }
    }

    /// The crossing the two wires reach in the fewest combined steps.
    fn part_two(&self) -> anyhow::Result<Answer> {
        match self
            .first
            .crossings(&self.second)
            .map(|(_, first, second)| first.saturating_add(second))
            .min()
        {
            Some(steps) => Ok(Answer::solved(steps.to_string())),
            None => Ok(Answer::None),
        }
    }
}
