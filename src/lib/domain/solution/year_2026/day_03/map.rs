use anyhow::{Context, bail, ensure};

use crate::domain::solution::common::point::Point;

/// The widest and tallest map accepted. Real inputs are around 141 square; the
/// cap only exists so corner math stays far inside [`i32`], which lets the hot
/// loop use wrapping arithmetic that can never actually wrap.
const MAX_SIDE: usize = 4096;

/// Bits in one bitset word.
const WORD_BITS: usize = 64;

/// The `#` cells of the puzzle input, stored twice: as a bitset for constant
/// time lookups and as a list for walking pairs.
///
/// Here `y` is the row index and grows downward, unlike [`Point`]'s usual
/// convention. Squares don't care which way the axis points.
#[derive(Debug, Clone, Default)]
pub(super) struct Map {
    width: i32,
    height: i32,
    words_per_row: usize,
    /// Row-major bitset, `words_per_row` words per row, bit `x % 64` of word
    /// `x / 64` set when `(x, y)` is a `#`.
    bits: Vec<u64>,
    /// Every `#` in reading order.
    points: Vec<Point>,
}

impl TryFrom<&str> for Map {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let lines: Vec<&str> = value.lines().collect();
        let width = lines.first().map_or(0, |line| line.len());
        let height = lines.len();
        ensure!(
            width <= MAX_SIDE && height <= MAX_SIDE,
            "map is {width} by {height}, past the {MAX_SIDE} limit"
        );
        let words_per_row = width.div_ceil(WORD_BITS);
        let mut bits = vec![0; words_per_row.saturating_mul(height)];
        let mut points = Vec::new();
        for (y, line) in lines.iter().enumerate() {
            if line.len() != width {
                bail!("rows must be consistent in length");
            }
            for (x, _) in line.bytes().enumerate().filter(|&(_, b)| b == b'#') {
                let word = y
                    .checked_mul(words_per_row)
                    .and_then(|n| n.checked_add(x / WORD_BITS))
                    .and_then(|i| bits.get_mut(i))
                    .context("bit index past the bitset")?;
                *word |= 1 << (x % WORD_BITS);
                points.push(Point::new(i32::try_from(x)?, i32::try_from(y)?));
            }
        }
        Ok(Self {
            width: i32::try_from(width)?,
            height: i32::try_from(height)?,
            words_per_row,
            bits,
            points,
        })
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Squares {
    pub(super) aligned: usize,
    pub(super) unaligned: usize,
}

impl Squares {
    pub(super) fn all(&self) -> usize {
        self.aligned.saturating_add(self.unaligned)
    }
}

/// The other two corners of the square with edge `first` to `second`, turning
/// the edge a fixed quarter turn.
///
/// Every coordinate is under [`MAX_SIDE`], so the results stay well inside
/// [`i32`] and the wrapping operations never wrap.
fn missing_corners_of(first: Point, second: Point) -> (Point, Point) {
    let dx = first.x.wrapping_sub(second.x);
    let dy = first.y.wrapping_sub(second.y);
    (
        Point::new(second.x.wrapping_sub(dy), second.y.wrapping_add(dx)),
        Point::new(first.x.wrapping_sub(dy), first.y.wrapping_add(dx)),
    )
}

impl Map {
    fn contains(&self, point: Point) -> bool {
        if !(0..self.width).contains(&point.x) || !(0..self.height).contains(&point.y) {
            return false;
        }
        let (Ok(x), Ok(y)) = (usize::try_from(point.x), usize::try_from(point.y)) else {
            return false;
        };
        let index = y
            .wrapping_mul(self.words_per_row)
            .wrapping_add(x / WORD_BITS);
        self.bits
            .get(index)
            .is_some_and(|word| word & (1 << (x % WORD_BITS)) != 0)
    }

    pub(super) fn squares(&self) -> Squares {
        let mut squares = Squares::default();
        let mut points = self.points.iter();
        while let Some(&first) = points.next() {
            for &second in points.clone() {
                let (third, fourth) = missing_corners_of(first, second);
                if self.contains(third) && self.contains(fourth) {
                    if first.y == second.y || first.x == second.x {
                        squares.aligned = squares.aligned.saturating_add(1);
                    } else {
                        squares.unaligned = squares.unaligned.saturating_add(1);
                    }
                }
            }
        }
        // The pair loop finds every square from exactly two of its edges.
        squares.aligned /= 2;
        squares.unaligned /= 2;
        squares
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts `map`'s squares as `(aligned, all)`.
    fn counts(map: &str) -> (usize, usize) {
        let squares = Map::try_from(map).unwrap().squares();
        (squares.aligned, squares.all())
    }

    #[test]
    fn one_square_at_the_corners() {
        assert_eq!(counts("#...#\n.....\n.....\n.....\n#...#"), (1, 1));
    }

    #[test]
    fn one_square_offset() {
        assert_eq!(counts(".#..#\n.....\n.....\n.#..#\n....."), (1, 1));
    }

    #[test]
    fn one_small_square() {
        assert_eq!(counts(".....\n.....\n.##..\n.##..\n....."), (1, 1));
    }

    #[test]
    fn two_nested_squares() {
        assert_eq!(counts("#..#\n.##.\n.##.\n#..#"), (2, 2));
    }

    #[test]
    fn two_squares_sharing_a_corner() {
        assert_eq!(counts("#...#\n.....\n..#.#\n.....\n#.#.#"), (2, 2));
    }

    #[test]
    fn two_wide_squares() {
        assert_eq!(
            counts("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            (2, 4)
        );
    }

    #[test]
    fn two_scattered_squares() {
        assert_eq!(counts(".##..\n.##.#\n.....\n#.##.\n..##."), (2, 3));
    }

    #[test]
    fn lattice_of_nine() {
        assert_eq!(counts("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), (5, 6));
    }

    #[test]
    fn full_five_by_five() {
        assert_eq!(counts("#####\n#####\n#####\n#####\n#####"), (30, 50));
    }

    #[test]
    fn tilted_one_way() {
        assert_eq!(counts(".#...\n....#\n.....\n#....\n...#."), (0, 1));
    }

    #[test]
    fn diamond() {
        assert_eq!(counts("..#..\n.....\n#...#\n.....\n..#.."), (0, 1));
    }

    #[test]
    fn tilted_the_other_way() {
        assert_eq!(
            counts("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
            (0, 1)
        );
    }

    #[test]
    fn three_by_three_points() {
        assert_eq!(
            counts("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
            (5, 6)
        );
    }

    #[test]
    fn rotated_grid() {
        assert_eq!(
            counts("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            (0, 6)
        );
    }

    #[test]
    fn mixed_five() {
        assert_eq!(counts("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), (1, 5));
    }

    #[test]
    fn full_seven_by_seven() {
        assert_eq!(
            counts("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            (91, 196)
        );
    }

    #[test]
    fn no_squares() {
        assert_eq!(counts("#....\n.....\n..#..\n.....\n....#"), (0, 0));
    }
}
