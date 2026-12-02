#[derive(Debug, Clone, Copy)]
pub(super) struct SlotInner {
    value: u16,
    count: u16,
}

impl SlotInner {
    pub(super) fn new(value: u16, count: u16) -> Self {
        Self { value, count }
    }
}

pub(crate) trait Slot: Copy {
    fn beats(self, other: Self) -> bool;
    fn value(&self) -> Option<u16>;
}

#[derive(Debug, Default, Clone, Copy)]
pub(super) struct TopSlot(Option<SlotInner>);

impl From<SlotInner> for TopSlot {
    fn from(value: SlotInner) -> Self {
        Self(Some(value))
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub(super) struct BottomSlot(Option<SlotInner>);

impl From<SlotInner> for BottomSlot {
    fn from(value: SlotInner) -> Self {
        Self(Some(value))
    }
}

impl Slot for TopSlot {
    fn beats(self, other: Self) -> bool {
        match (self.0, other.0) {
            (None, None | Some(_)) => false,
            (Some(_), None) => true,
            (Some(s), Some(o)) => s.count > o.count,
        }
    }

    fn value(&self) -> Option<u16> {
        self.0.map(|s| s.value)
    }
}

impl Slot for BottomSlot {
    fn beats(self, other: Self) -> bool {
        match (self.0, other.0) {
            (None, None | Some(_)) => false,
            (Some(_), None) => true,
            (Some(s), Some(o)) => s.count < o.count,
        }
    }

    fn value(&self) -> Option<u16> {
        self.0.map(|s| s.value)
    }
}

#[derive(Debug)]
pub(super) struct LeaderBoard {
    top: Podium<TopSlot>,
    bottom: Podium<BottomSlot>,
}

impl LeaderBoard {
    pub(super) fn top(&self) -> &Podium<TopSlot> {
        &self.top
    }
    pub(super) fn bottom(&self) -> &Podium<BottomSlot> {
        &self.bottom
    }
}

#[derive(Debug)]
pub(super) struct Podium<T>([T; 3]);

impl<T: Default> Default for Podium<T> {
    fn default() -> Self {
        Self(Default::default())
    }
}

impl<T: Slot> Podium<T> {
    #[expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "indices stay within the fixed array of 3, and i starts at 1"
    )]
    pub(super) fn consider(&mut self, new: T) {
        if new.beats(self.0[2]) {
            self.0[2] = new;
            for i in (1..3).rev() {
                if self.0[i].beats(self.0[i - 1]) {
                    self.0.swap(i, i - 1);
                }
            }
        }
    }

    pub(super) fn score(&self) -> u32 {
        self.0
            .into_iter()
            .filter_map(|s| s.value().map(u32::from))
            .product()
    }
}

/// One slot per three-digit number, 100 through 999.
const LIMIT: usize = 900;
/// The smallest three-digit number, counted at index 0.
const OFFSET: u16 = 100;

impl<I: Iterator<Item = u16>> From<I> for LeaderBoard {
    #[expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "every input line is a three-digit number"
    )]
    fn from(value: I) -> Self {
        let mut counts = [0_u16; LIMIT];
        for key in value {
            counts[usize::from(key - OFFSET)] += 1;
        }
        let mut top = Podium::<TopSlot>::default();
        let mut bottom = Podium::<BottomSlot>::default();
        for new in (OFFSET..)
            .zip(counts)
            .filter(|(_, c)| *c > 0)
            .map(|(value, count)| SlotInner::new(value, count))
        {
            top.consider(new.into());
            bottom.consider(new.into());
        }
        Self { top, bottom }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_slot_none_loses() {
        let a: TopSlot = SlotInner::new(0, 0).into();
        let b = TopSlot(None);
        assert!(a.beats(b));
    }

    #[test]
    fn bottom_slot_none_loses() {
        let a: BottomSlot = SlotInner::new(0, 0).into();
        let b = BottomSlot(None);
        assert!(a.beats(b));
    }

    #[test]
    fn top_slot_regular_comparison() {
        let a: TopSlot = SlotInner::new(0, 2).into();
        let b: TopSlot = SlotInner::new(0, 1).into();
        assert!(a.beats(b));
    }

    #[test]
    fn bottom_slot_regular_comparison() {
        let a: BottomSlot = SlotInner::new(0, 1).into();
        let b: BottomSlot = SlotInner::new(0, 2).into();
        assert!(a.beats(b));
    }

    #[test]
    fn none_never_beats() {
        assert!(!TopSlot(None).beats(TopSlot(None)));
        assert!(!BottomSlot(None).beats(BottomSlot(None)));
        assert!(!TopSlot(None).beats(SlotInner::new(1, 1).into()));
        assert!(!BottomSlot(None).beats(SlotInner::new(1, 1).into()));
    }

    #[test]
    fn a_tie_does_not_beat() {
        let a: TopSlot = SlotInner::new(1, 3).into();
        let b: TopSlot = SlotInner::new(2, 3).into();
        assert!(!a.beats(b));
        let a: BottomSlot = SlotInner::new(1, 3).into();
        let b: BottomSlot = SlotInner::new(2, 3).into();
        assert!(!a.beats(b));
    }

    fn values<T: Slot>(podium: &Podium<T>) -> [Option<u16>; 3] {
        podium.0.map(|slot| slot.value())
    }

    /// Counts 6 down to 1 for 100 through 600, fed interleaved so input order
    /// can't be what sorts them.
    fn six_counts() -> LeaderBoard {
        let input: [u16; 21] = [
            600, 100, 500, 200, 100, 400, 300, 100, 500, 200, 400, 100, 300, 200, 400, 100, 300,
            200, 100, 300, 200,
        ];
        LeaderBoard::from(input.into_iter())
    }

    #[test]
    fn top_keeps_the_three_most_common_in_order() {
        let board = six_counts();
        assert_eq!(values(board.top()), [Some(100), Some(200), Some(300)]);
        assert_eq!(board.top().score(), 100 * 200 * 300);
    }

    #[test]
    fn bottom_keeps_the_three_least_common_in_order() {
        let board = six_counts();
        assert_eq!(values(board.bottom()), [Some(600), Some(500), Some(400)]);
        assert_eq!(board.bottom().score(), 600 * 500 * 400);
    }

    #[test]
    fn a_newcomer_climbs_to_first() {
        let mut podium = Podium::<TopSlot>::default();
        for (value, count) in [(1, 1), (2, 2), (3, 3), (4, 10)] {
            podium.consider(SlotInner::new(value, count).into());
        }
        assert_eq!(values(&podium), [Some(4), Some(3), Some(2)]);
    }

    #[test]
    fn a_tie_with_third_place_stays_out() {
        let mut podium = Podium::<TopSlot>::default();
        for (value, count) in [(1, 3), (2, 2), (3, 1), (4, 1)] {
            podium.consider(SlotInner::new(value, count).into());
        }
        assert_eq!(values(&podium), [Some(1), Some(2), Some(3)]);
    }

    #[test]
    fn fewer_than_three_numbers_leave_slots_empty() {
        let board = LeaderBoard::from([100_u16, 100, 200].into_iter());
        assert_eq!(values(board.top()), [Some(100), Some(200), None]);
        assert_eq!(values(board.bottom()), [Some(200), Some(100), None]);
        assert_eq!(board.top().score(), 100 * 200);
    }

    #[test]
    fn the_edges_of_the_range_fit() {
        let board = LeaderBoard::from([100_u16, 999, 999].into_iter());
        assert_eq!(values(board.top()), [Some(999), Some(100), None]);
    }
}
