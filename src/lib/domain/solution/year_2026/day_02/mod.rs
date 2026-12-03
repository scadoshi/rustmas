mod rainbow;

use std::cell::OnceCell;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::year_2026::day_02::rainbow::{MetaData, Raw};

#[derive(Debug)]
pub(crate) struct Puzzle {
    raw: Raw,
    metadata: OnceCell<MetaData>,
}

impl Puzzle {
    fn metadata(&self) -> &MetaData {
        self.metadata.get_or_init(|| MetaData::from(&self.raw))
    }
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            raw: Raw::try_from(input.as_ref())?,
            metadata: OnceCell::new(),
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(self.metadata().steps().to_string()))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(
            self.metadata().map().max_steps().to_string(),
        ))
    }
}
