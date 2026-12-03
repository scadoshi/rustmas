mod leaderboard;

use std::cell::OnceCell;

use crate::domain::solution::Solution;
use crate::domain::solution::answer::Answer;
use crate::domain::solution::year_2026::day_01::leaderboard::LeaderBoard;

#[derive(Debug)]
pub(crate) struct Puzzle {
    input: String,
    leaderboard: OnceCell<LeaderBoard>,
}

impl Puzzle {
    fn leaderboard(&self) -> &LeaderBoard {
        #[expect(
            clippy::unwrap_used,
            reason = "every input line is a three-digit number"
        )]
        self.leaderboard
            .get_or_init(|| LeaderBoard::from(self.input.lines().map(|l| l.parse().unwrap())))
    }
}

impl Solution for Puzzle {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self> {
        Ok(Self {
            input: input.as_ref().to_string(),
            leaderboard: OnceCell::new(),
        })
    }

    fn part_one(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(self.leaderboard().top().score().to_string()))
    }

    fn part_two(&self) -> anyhow::Result<Answer> {
        Ok(Answer::solved(
            self.leaderboard().bottom().score().to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 100 four times, 200 three, 300 twice, 400 once.
    const SMALL: &str = "100\n200\n100\n300\n100\n200\n400\n200\n300\n100";

    #[test]
    fn a_small_input() {
        let puzzle = Puzzle::new(SMALL).unwrap();
        assert_eq!(puzzle.part_one().unwrap(), Answer::solved("6000000"));
        assert_eq!(puzzle.part_two().unwrap(), Answer::solved("24000000"));
    }

    /// The leaderboard is built by whichever part runs first.
    #[test]
    fn part_two_first_gives_the_same_answers() {
        let puzzle = Puzzle::new(SMALL).unwrap();
        assert_eq!(puzzle.part_two().unwrap(), Answer::solved("24000000"));
        assert_eq!(puzzle.part_one().unwrap(), Answer::solved("6000000"));
    }
}
