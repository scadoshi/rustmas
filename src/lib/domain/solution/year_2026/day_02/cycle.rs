use anyhow::bail;

const LEN: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(super) struct CycleIndex(u8);

impl TryFrom<char> for CycleIndex {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(Self(match value {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            x => bail!("invalid char: {x:?}"),
        }))
    }
}

impl CycleIndex {
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "inputs limited to 0 to 5 u8s"
    )]
    pub(super) fn steps_to(&self, finish: CycleIndex) -> u8 {
        if *self == finish {
            return LEN;
        }
        let offset: u8 = if *self > finish { LEN } else { 0 };
        (finish.0 + offset) - self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intra_cycle_step() {
        let cases = [
            ('r', 'o', 1),
            ('r', 'y', 2),
            ('r', 'g', 3),
            ('r', 'b', 4),
            ('r', 'v', 5),
        ];
        for (s, f, expected) in cases {
            let start = CycleIndex::try_from(s).unwrap();
            let finish = CycleIndex::try_from(f).unwrap();
            assert_eq!(
                start.steps_to(finish),
                expected,
                "start = {s:?}, finish = {f:?}"
            );
        }
    }

    #[test]
    fn inter_cycle_step() {
        let cases = [
            ('v', 'r', 1),
            ('v', 'o', 2),
            ('v', 'y', 3),
            ('v', 'g', 4),
            ('v', 'b', 5),
            ('v', 'v', 6),
        ];
        for (s, f, expected) in cases {
            let start = CycleIndex::try_from(s).unwrap();
            let finish = CycleIndex::try_from(f).unwrap();
            assert_eq!(
                start.steps_to(finish),
                expected,
                "start = {s:?}, finish = {f:?}"
            );
        }
    }
}
