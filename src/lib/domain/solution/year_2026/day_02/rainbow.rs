use std::ops::Deref;

use anyhow::bail;

pub(super) const LEN: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(super) struct Index(u8);

#[expect(
    clippy::arithmetic_side_effects,
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "index limited to 0 to 5 u8s; LEN fits in u8"
)]
impl Index {
    pub(super) fn steps_to(&self, finish: Index) -> u8 {
        let len = LEN as u8;
        if *self == finish {
            return len;
        }
        let offset: u8 = if *self > finish { len } else { 0 };
        (finish.0 + offset) - self.0
    }

    pub(super) fn back(self) -> Self {
        let len = LEN as u8;
        let padded = self.0 + len - 1;
        Self(padded % len)
    }
}

impl TryFrom<char> for Index {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(Self(match value.to_ascii_lowercase() {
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

impl Deref for Index {
    type Target = u8;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug)]
pub(super) struct Raw(Vec<Index>);

impl FromIterator<Index> for Raw {
    fn from_iter<I: IntoIterator<Item = Index>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl TryFrom<&str> for Raw {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(Self(
            value
                .trim()
                .chars()
                .map(Index::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

impl Deref for Raw {
    type Target = [Index];

    fn deref(&self) -> &Self::Target {
        self.0.as_slice()
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub(super) struct Map([u16; LEN]);

impl Map {
    #[expect(clippy::indexing_slicing, reason = "index fits into map")]
    fn get(&self, i: Index) -> u16 {
        self.0[usize::from(*i)]
    }

    #[expect(clippy::unwrap_used, reason = "index fits into map")]
    fn get_mut(&mut self, i: Index) -> &mut u16 {
        self.0.get_mut(usize::from(*i)).unwrap()
    }

    fn is_empty(&self) -> bool {
        self.0.iter().all(|&c| c == 0)
    }

    fn contains(&self, i: Index) -> bool {
        self.get(i) > 0
    }

    fn increment(&mut self, i: Index) {
        let count = self.get_mut(i);
        *count = count.saturating_add(1);
    }

    fn decrement(&mut self, i: Index) {
        let count = self.get_mut(i);
        *count = count.saturating_sub(1);
    }

    fn clear_at(&mut self, i: Index) {
        *self.get_mut(i) = 0;
    }

    fn furthest_from(&self, from: Index) -> Option<Index> {
        if self.is_empty() {
            return None;
        }
        let mut i = from;
        loop {
            if self.contains(i) {
                return Some(i);
            }
            i = i.back();
        }
    }

    #[expect(
        clippy::as_conversions,
        clippy::expect_used,
        clippy::cast_possible_truncation,
        clippy::arithmetic_side_effects,
        reason = "LEN fits in u32"
    )]
    pub(super) fn max_steps(self) -> u32 {
        let mut map = self;
        let mut position = Index::default();
        let mut steps: u32 = 0;
        while !map.is_empty() {
            if map.contains(position) {
                steps = steps.saturating_add(u32::from(map.get(position)) * LEN as u32);
                map.clear_at(position);
            } else {
                let furthest = map.furthest_from(position).expect("map not empty");
                let distance = u32::from(position.steps_to(furthest));
                map.decrement(furthest);
                steps = steps.saturating_add(distance);
                position = furthest;
            }
        }
        steps
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub(super) struct MetaData {
    steps: u32,
    map: Map,
}

impl MetaData {
    fn add_steps(&mut self, steps: u32) {
        self.steps = self.steps.saturating_add(steps);
    }

    pub(super) fn steps(&self) -> u32 {
        self.steps
    }

    pub(super) fn map(&self) -> Map {
        self.map
    }
}

impl From<&Raw> for MetaData {
    fn from(value: &Raw) -> Self {
        value
            .0
            .iter()
            .fold((MetaData::default(), Index::default()), |(mut m, i), &j| {
                m.add_steps(u32::from(i.steps_to(j)));
                m.map.increment(j);
                (m, j)
            })
            .0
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
            let start = Index::try_from(s).unwrap();
            let finish = Index::try_from(f).unwrap();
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
            let start = Index::try_from(s).unwrap();
            let finish = Index::try_from(f).unwrap();
            assert_eq!(
                start.steps_to(finish),
                expected,
                "start = {s:?}, finish = {f:?}"
            );
        }
    }

    #[test]
    fn examples() {
        let cases = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];
        for (str, expected) in cases {
            let raw = Raw::try_from(str).unwrap();
            let metadata = MetaData::from(&raw);
            assert_eq!(metadata.steps, expected, "input = {str:?}");
        }
    }

    fn idx(c: char) -> Index {
        Index::try_from(c).unwrap()
    }

    #[test]
    fn an_unknown_char_is_an_error() {
        assert!(Index::try_from('x').is_err());
        assert!(Index::try_from('X').is_err());
    }

    #[test]
    fn uppercase_parses_like_lowercase() {
        assert_eq!(idx('R'), idx('r'));
        assert_eq!(idx('V'), idx('v'));
    }

    #[test]
    fn back_steps_one_color_down() {
        assert_eq!(idx('o').back(), idx('r'));
        assert_eq!(idx('v').back(), idx('b'));
    }

    #[test]
    fn back_wraps_from_red_to_violet() {
        assert_eq!(idx('r').back(), idx('v'));
    }

    #[test]
    fn six_backs_come_full_circle() {
        let mut i = idx('g');
        for _ in 0..LEN {
            i = i.back();
        }
        assert_eq!(i, idx('g'));
    }

    #[test]
    fn raw_trims_and_parses_every_char() {
        let raw = Raw::try_from("  rov\n").unwrap();
        assert_eq!(&*raw, &[idx('r'), idx('o'), idx('v')]);
    }

    #[test]
    fn raw_rejects_a_bad_char_anywhere() {
        assert!(Raw::try_from("roxv").is_err());
    }

    #[test]
    fn a_new_map_is_empty() {
        let map = Map::default();
        assert!(map.is_empty());
        assert!(!map.contains(idx('r')));
    }

    #[test]
    fn increment_and_get_count_per_color() {
        let mut map = Map::default();
        map.increment(idx('y'));
        map.increment(idx('y'));
        map.increment(idx('b'));
        assert_eq!(map.get(idx('y')), 2);
        assert_eq!(map.get(idx('b')), 1);
        assert_eq!(map.get(idx('r')), 0);
        assert!(map.contains(idx('y')));
        assert!(!map.is_empty());
    }

    #[test]
    fn decrement_stops_at_zero() {
        let mut map = Map::default();
        map.increment(idx('g'));
        map.decrement(idx('g'));
        map.decrement(idx('g'));
        assert_eq!(map.get(idx('g')), 0);
        assert!(map.is_empty());
    }

    #[test]
    fn clear_at_empties_one_color_only() {
        let mut map = Map([3, 2, 0, 0, 0, 1]);
        map.clear_at(idx('r'));
        assert_eq!(map.get(idx('r')), 0);
        assert_eq!(map.get(idx('o')), 2);
        assert_eq!(map.get(idx('v')), 1);
    }

    #[test]
    fn get_mut_writes_through() {
        let mut map = Map::default();
        *map.get_mut(idx('v')) = 7;
        assert_eq!(map.get(idx('v')), 7);
    }

    /// Walks backward from `from`, so the first hit is the color the most
    /// forward steps away.
    #[test]
    fn furthest_from_picks_the_most_steps_away() {
        let map = Map([0, 1, 0, 1, 0, 0]);
        assert_eq!(map.furthest_from(idx('r')), Some(idx('g')));
        assert_eq!(map.furthest_from(idx('y')), Some(idx('o')));
        assert_eq!(map.furthest_from(idx('b')), Some(idx('g')));
    }

    #[test]
    fn furthest_from_wraps_past_red() {
        let map = Map([0, 0, 0, 0, 0, 1]);
        assert_eq!(map.furthest_from(idx('o')), Some(idx('v')));
    }

    #[test]
    fn furthest_from_picks_its_own_color_first() {
        let map = Map([0, 0, 0, 4, 0, 0]);
        assert_eq!(map.furthest_from(idx('g')), Some(idx('g')));
        let map = Map([1, 1, 1, 4, 1, 1]);
        assert_eq!(map.furthest_from(idx('g')), Some(idx('g')));
    }

    #[test]
    fn furthest_from_an_empty_map_is_none() {
        assert_eq!(Map::default().furthest_from(idx('r')), None);
    }

    #[test]
    fn metadata_steps_match_a_single_jump() {
        let raw = Raw::try_from("g").unwrap();
        assert_eq!(MetaData::from(&raw).steps(), 3);
    }

    /// The part two examples from the puzzle text.
    #[test]
    fn part_two_examples() {
        let cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (str, expected) in cases {
            let raw = Raw::try_from(str).unwrap();
            let metadata = MetaData::from(&raw);
            assert_eq!(metadata.map().max_steps(), expected, "input = {str:?}");
        }
    }
}
