//! A reactor report and the safety rule both parts check it against.

use std::num::ParseIntError;
use std::str::FromStr;

/// One reactor report: the levels it read, in order.
#[derive(Debug, Clone)]
pub(super) struct Report(Vec<i32>);

impl FromStr for Report {
    type Err = ParseIntError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

/// Safe when every step is 1 to 3 in the same direction.
///
/// Steps are taken in [`i64`], where the gap between two [`i32`] levels
/// always fits.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "the gap between two i32 levels always fits an i64"
)]
fn is_safe(levels: &[i32]) -> bool {
    let steps = || {
        levels
            .array_windows()
            .map(|&[from, to]| i64::from(to) - i64::from(from))
    };
    steps().all(|step| (1..=3).contains(&step)) || steps().all(|step| (-3..=-1).contains(&step))
}

impl Report {
    /// Whether every step is 1 to 3 in the same direction, with no level removed.
    pub(super) fn is_safe(&self) -> bool {
        is_safe(&self.0)
    }

    /// Safe as is, or safe once any single level is removed.
    pub(super) fn is_safe_dampened(&self) -> bool {
        self.is_safe()
            || (0..self.0.len()).any(|skip| {
                let without: Vec<i32> = self
                    .0
                    .iter()
                    .enumerate()
                    .filter(|&(i, _)| i != skip)
                    .map(|(_, &level)| level)
                    .collect();
                is_safe(&without)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(s: &str) -> Report {
        s.parse().unwrap()
    }

    /// The puzzle's six example reports.
    #[test]
    fn the_examples_are_safe_or_not() {
        assert!(report("7 6 4 2 1").is_safe());
        assert!(!report("1 2 7 8 9").is_safe(), "a jump of 5");
        assert!(!report("9 7 6 2 1").is_safe(), "a drop of 4");
        assert!(!report("1 3 2 4 5").is_safe(), "changes direction");
        assert!(!report("8 6 4 4 1").is_safe(), "a repeat");
        assert!(report("1 3 6 7 9").is_safe());
    }

    #[test]
    fn dampening_forgives_one_level() {
        assert!(report("1 3 2 4 5").is_safe_dampened());
        assert!(report("8 6 4 4 1").is_safe_dampened());
        assert!(!report("1 2 7 8 9").is_safe_dampened());
    }

    /// A step from the bottom of an `i32` to the top is far more than 3.
    #[test]
    fn a_step_across_the_whole_i32_range_is_unsafe() {
        assert!(!report("-2147483648 2147483647").is_safe());
        assert!(!report("2147483647 -2147483648").is_safe());
    }
}
