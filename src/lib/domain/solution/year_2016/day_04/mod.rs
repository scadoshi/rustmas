//! Day 4, Security Through Obscurity: each line is an encrypted room name, a sector id and a checksum. Part one sums the ids of rooms whose checksum is right; part two decrypts the names with a shift cipher and finds the one about the North Pole.

mod room;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::common::parse;
use crate::domain::solution::year_2016::day_04::room::Room;

/// The kiosk's list of rooms.
#[derive(Debug)]
pub(crate) struct Puzzle {
    /// One per non-blank line, decoys included.
    rooms: Vec<Room>,
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            rooms: parse::lines(input.as_ref())?,
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        let total: u32 = self
            .rooms
            .iter()
            .filter(|room| room.is_real())
            .map(|room| room.id)
            .sum();
        Ok(Answer::solved(total.to_string()))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        match self
            .rooms
            .iter()
            .find(|room| room.decrypted_name().contains("northpole"))
        {
            Some(room) => Ok(Answer::solved(room.id.to_string())),
            None => Ok(Answer::None),
        }
    }
}
