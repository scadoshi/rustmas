mod map;

use std::sync::OnceLock;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::year_2026::day_03::map::{Map, Squares};

#[derive(Debug)]
pub(crate) struct Puzzle {
    map: Map,
    squares: OnceLock<Squares>,
}

impl Puzzle {
    fn squares(&self) -> &Squares {
        self.squares.get_or_init(|| self.map.squares())
    }
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            map: Map::try_from(input.as_ref())?,
            squares: OnceLock::new(),
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(self.squares().aligned.to_string()))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(self.squares().all().to_string()))
    }
}
