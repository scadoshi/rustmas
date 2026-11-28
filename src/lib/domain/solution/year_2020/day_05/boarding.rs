use std::str::FromStr;

use anyhow::anyhow;
use thiserror::Error;

use crate::domain::solution::year_2020::day_05::direction::{
    ColumnDirection, InvalidColumnDirection, InvalidRowDirection, RowDirection, id_from_directions,
};

const PASS_LEN: usize = 10;

const ROW_DIRECTION_COUNT: usize = 7;
const COLUMN_DIRECTION_COUNT: usize = 3;

#[derive(Debug, Clone)]
pub(super) struct Pass {
    row_directions: [RowDirection; ROW_DIRECTION_COUNT],
    column_directions: [ColumnDirection; COLUMN_DIRECTION_COUNT],
}

#[derive(Debug, Error, PartialEq)]
pub(super) enum InvalidPass {
    #[error("must be {PASS_LEN} characters")]
    Length,
    #[error(transparent)]
    InvalidRowDirection(#[from] InvalidRowDirection),
    #[error(transparent)]
    InvalidColumnDirection(#[from] InvalidColumnDirection),
}

impl FromStr for Pass {
    type Err = InvalidPass;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.chars().count() != PASS_LEN {
            return Err(InvalidPass::Length);
        }
        #[expect(
            clippy::expect_used,
            reason = "the length check guarantees enough chars, so the collect holds exactly the array's count"
        )]
        let row_directions: [RowDirection; ROW_DIRECTION_COUNT] = s
            .chars()
            .take(ROW_DIRECTION_COUNT)
            .map(RowDirection::try_from)
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .expect("the length check guarantees exactly ROW_DIRECTION_COUNT");
        #[expect(
            clippy::expect_used,
            reason = "the length check guarantees enough chars, so the collect holds exactly the array's count"
        )]
        let column_directions: [ColumnDirection; COLUMN_DIRECTION_COUNT] = s
            .chars()
            .skip(ROW_DIRECTION_COUNT)
            .take(COLUMN_DIRECTION_COUNT)
            .map(ColumnDirection::try_from)
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .expect("the length check guarantees exactly COLUMN_DIRECTION_COUNT");
        Ok(Self {
            row_directions,
            column_directions,
        })
    }
}

impl Pass {
    fn column_directions(&self) -> &[ColumnDirection] {
        &self.column_directions
    }

    fn row_directions(&self) -> &[RowDirection] {
        &self.row_directions
    }

    pub(super) fn seat_id(&self) -> anyhow::Result<u16> {
        id_from_directions(self.row_directions())?
            .checked_mul(8)
            .ok_or_else(|| anyhow!(""))?
            .checked_add(id_from_directions(self.column_directions())?)
            .ok_or_else(|| anyhow!(""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four passes from the puzzle text.
    #[test]
    fn parse_example_passes() {
        use ColumnDirection::{Left as L, Right as R};
        use RowDirection::{Back as B, Front as F};
        let cases = [
            ("FBFBBFFRLR", [F, B, F, B, B, F, F], [R, L, R]),
            ("BFFFBBFRRR", [B, F, F, F, B, B, F], [R, R, R]),
            ("FFFBBBFRRR", [F, F, F, B, B, B, F], [R, R, R]),
            ("BBFFBBFRLL", [B, B, F, F, B, B, F], [R, L, L]),
        ];
        for (input, rows, columns) in cases {
            let pass: Pass = input.parse().unwrap();
            assert_eq!(pass.row_directions, rows, "input = {input:?}");
            assert_eq!(pass.column_directions, columns, "input = {input:?}");
        }
    }

    #[test]
    fn rejects_wrong_length() {
        for input in ["", "FBFBBFFRL", "FBFBBFFRLRR"] {
            assert_eq!(
                input.parse::<Pass>().unwrap_err(),
                InvalidPass::Length,
                "input = {input:?}"
            );
        }
    }

    #[test]
    fn rejects_invalid_row_characters() {
        let cases = [
            ('P', "PBFBBFFRLR"),
            ('E', "FEFBBFFRLR"),
            ('L', "FBLBBFFRLR"),
            ('R', "FBFBBFRRLR"),
        ];
        for (culprit, input) in cases {
            let expected = InvalidPass::from(RowDirection::try_from(culprit).unwrap_err());
            assert_eq!(
                input.parse::<Pass>().unwrap_err(),
                expected,
                "input = {input:?}"
            );
        }
    }

    #[test]
    fn rejects_invalid_column_characters() {
        let cases = [
            ('E', "FBFBBFFELR"),
            ('F', "FBFBBFFRFR"),
            ('B', "FBFBBFFRLB"),
        ];
        for (culprit, input) in cases {
            let expected = InvalidPass::from(ColumnDirection::try_from(culprit).unwrap_err());
            assert_eq!(
                input.parse::<Pass>().unwrap_err(),
                expected,
                "input = {input:?}"
            );
        }
    }
}
