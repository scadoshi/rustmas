use anyhow::Context;

use crate::domain::solution::year_2026::day_02::cycle::CycleIndex;

#[derive(Debug)]
pub(super) struct Instructions(Vec<char>);

impl FromIterator<char> for Instructions {
    fn from_iter<I: IntoIterator<Item = char>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl Instructions {
    pub(super) fn distance(&self) -> anyhow::Result<u32> {
        self.0
            .iter()
            .try_fold((CycleIndex::default(), 0_u32), |(current, steps), c| {
                let next = CycleIndex::try_from(*c)?;
                steps
                    .checked_add(u32::from(current.steps_to(next)))
                    .context("steps overflowed")
                    .map(|steps| (next, steps))
            })
            .map(|(_, steps)| steps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let cases = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];
        for (str, expected) in cases {
            let instructions = Instructions::from_iter(str.chars());
            assert_eq!(
                instructions.distance().unwrap(),
                expected,
                "input = {str:?}"
            );
        }
    }
}
