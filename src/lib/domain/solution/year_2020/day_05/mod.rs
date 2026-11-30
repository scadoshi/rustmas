//! Binary Boarding: decode each boarding pass into a seat ID and take the highest, then find the one missing seat between taken ones.
//!
//! Each letter halves the range of rows or columns left. The missing seat is the gap between the sum of the IDs and the sum of every ID from lowest to highest.

mod boarding;
mod direction;

use std::cell::OnceCell;

use anyhow::{Context, anyhow, bail};

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::common::parse;
use crate::domain::solution::year_2020::day_05::boarding::Pass;

#[derive(Debug)]
pub(crate) struct Puzzle {
    input: Vec<boarding::Pass>,
    ids: OnceCell<Box<[u16]>>,
}

impl Puzzle {
    fn ids(&self) -> anyhow::Result<&[u16]> {
        if let Some(ids) = self.ids.get() {
            return Ok(ids);
        }
        let computed = self
            .input
            .iter()
            .map(Pass::seat_id)
            .collect::<Result<Box<[u16]>, _>>()?;
        Ok(self.ids.get_or_init(|| computed))
    }
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            input: parse::lines(input.as_ref())?,
            ids: OnceCell::new(),
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(
            self.ids()?
                .iter()
                .max()
                .ok_or_else(|| anyhow!("no max found"))?
                .to_string(),
        ))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        let ids = self.ids()?;
        let mut start: Option<u16> = None;
        let mut end: Option<u16> = None;
        let mut actual_total: u32 = 0;
        for &id in ids {
            start = Some(start.map_or(id, |start| start.min(id)));
            end = Some(end.map_or(id, |end| end.max(id)));
            actual_total = actual_total
                .checked_add(u32::from(id))
                .context("sum of ids overflowed")?;
        }
        let (Some(start), Some(end)) = (start, end) else {
            bail!("no boarding passes to find a seat between")
        };
        let start = u32::from(start);
        let end = u32::from(end);
        let len = end
            .checked_sub(start)
            .and_then(|v| v.checked_add(1))
            .context("failed to get len")?;
        let expected_total = start
            .checked_add(end)
            .and_then(|v| v.checked_mul(len))
            .and_then(|v| v.checked_div(2))
            .ok_or_else(|| anyhow!("expected_total overflowed"))?;
        let missing_id = expected_total
            .checked_sub(actual_total)
            .context("expected minus actual underflowed")?;
        Ok(Answer::solved(missing_id.to_string()))
    }
}
