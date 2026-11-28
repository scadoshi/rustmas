use anyhow::Context;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
#[error("{0} is not valid; only 'f' and 'b' are valid row directions")]
pub(super) struct InvalidRowDirection(char);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RowDirection {
    Front,
    Back,
}

impl TryFrom<char> for RowDirection {
    type Error = InvalidRowDirection;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value.to_ascii_lowercase() {
            'f' => Self::Front,
            'b' => Self::Back,
            _ => return Err(InvalidRowDirection(value)),
        })
    }
}

#[derive(Debug, Error, PartialEq)]
#[error("{0} is not valid; only 'l' and 'r' are valid column directions")]
pub(super) struct InvalidColumnDirection(char);

impl TryFrom<char> for ColumnDirection {
    type Error = InvalidColumnDirection;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value.to_ascii_lowercase() {
            'l' => Self::Left,
            'r' => Self::Right,
            _ => return Err(InvalidColumnDirection(value)),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ColumnDirection {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Direction {
    Near,
    Far,
}

impl From<RowDirection> for Direction {
    fn from(value: RowDirection) -> Self {
        match value {
            RowDirection::Front => Self::Near,
            RowDirection::Back => Self::Far,
        }
    }
}

impl From<ColumnDirection> for Direction {
    fn from(value: ColumnDirection) -> Self {
        match value {
            ColumnDirection::Left => Self::Near,
            ColumnDirection::Right => Self::Far,
        }
    }
}

pub(super) fn id_from_directions<T>(directions: &[T]) -> anyhow::Result<u16>
where
    T: Into<Direction> + Copy,
{
    let degree =
        u32::try_from(directions.len()).context("directions length doesn't fit into u32")?;
    let limit = 2_usize.checked_pow(degree).context("limit overflowed")?;
    u16::try_from(
        directions
            .iter()
            .fold(0..limit, |rng, dir| {
                #[expect(
                    clippy::expect_used,
                    reason = "adding half a range's length to its start is safe"
                )]
                let half = rng
                    .start
                    .checked_add(rng.len() / 2)
                    .expect("adding a range's half to its length overflowed");
                match (*dir).into() {
                    Direction::Near => rng.start..half,
                    Direction::Far => half..rng.end,
                }
            })
            .start,
    )
    .context("range start doesn't fit in u16")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_direction_from_char() {
        let cases = [
            ('f', RowDirection::Front),
            ('F', RowDirection::Front),
            ('b', RowDirection::Back),
            ('B', RowDirection::Back),
        ];
        for (input, expected) in cases {
            assert_eq!(
                RowDirection::try_from(input),
                Ok(expected),
                "input = {input:?}"
            );
        }
    }

    #[test]
    fn row_direction_rejects_other_chars() {
        for input in ['l', 'R', 'x', '0', ' ', '\u{e9}'] {
            assert_eq!(
                RowDirection::try_from(input),
                Err(InvalidRowDirection(input)),
                "input = {input:?}"
            );
        }
    }

    #[test]
    fn column_direction_from_char() {
        let cases = [
            ('l', ColumnDirection::Left),
            ('L', ColumnDirection::Left),
            ('r', ColumnDirection::Right),
            ('R', ColumnDirection::Right),
        ];
        for (input, expected) in cases {
            assert_eq!(
                ColumnDirection::try_from(input),
                Ok(expected),
                "input = {input:?}"
            );
        }
    }

    #[test]
    fn column_direction_rejects_other_chars() {
        for input in ['f', 'B', 'x', '0', ' ', '\u{e9}'] {
            assert_eq!(
                ColumnDirection::try_from(input),
                Err(InvalidColumnDirection(input)),
                "input = {input:?}"
            );
        }
    }

    #[test]
    fn row_direction_to_direction() {
        assert_eq!(Direction::from(RowDirection::Front), Direction::Near);
        assert_eq!(Direction::from(RowDirection::Back), Direction::Far);
    }

    #[test]
    fn column_direction_to_direction() {
        assert_eq!(Direction::from(ColumnDirection::Left), Direction::Near);
        assert_eq!(Direction::from(ColumnDirection::Right), Direction::Far);
    }

    /// Rows and columns from the puzzle text: row 44 column 5, row 70 column 7,
    /// row 14 column 7, row 102 column 4.
    #[test]
    fn id_from_example_directions() {
        use Direction::{Far, Near};
        let rows = [
            ([Near, Far, Near, Far, Far, Near, Near], 44),
            ([Far, Near, Near, Near, Far, Far, Near], 70),
            ([Near, Near, Near, Far, Far, Far, Near], 14),
            ([Far, Far, Near, Near, Far, Far, Near], 102),
        ];
        for (directions, expected) in rows {
            assert_eq!(
                id_from_directions(&directions).unwrap(),
                expected,
                "row {directions:?}"
            );
        }
        let columns = [
            ([Far, Near, Far], 5),
            ([Far, Far, Far], 7),
            ([Far, Near, Near], 4),
        ];
        for (directions, expected) in columns {
            assert_eq!(
                id_from_directions(&directions).unwrap(),
                expected,
                "column {directions:?}"
            );
        }
    }

    #[test]
    fn id_from_extremes() {
        use Direction::{Far, Near};
        assert_eq!(id_from_directions(&[Near; 7]).unwrap(), 0);
        assert_eq!(id_from_directions(&[Far; 7]).unwrap(), 127);
        assert_eq!(id_from_directions(&[Near; 3]).unwrap(), 0);
        assert_eq!(id_from_directions(&[Far; 3]).unwrap(), 7);
        assert_eq!(id_from_directions::<RowDirection>(&[]).unwrap(), 0);
    }
}
