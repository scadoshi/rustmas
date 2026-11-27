//! Rock paper scissors rounds, scored the way the strategy guide says.

use std::str::FromStr;

use thiserror::Error;

/// A letter outside `A` to `C` and `X` to `Z`, in either case.
#[derive(Debug, Error)]
#[error("expected a play, `a` to `c` or `x` to `z`")]
pub(super) struct InvalidPlay;

/// A shape thrown in one round. `A` or `X` is rock, `B` or `Y` paper, `C` or `Z` scissors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Play {
    /// Beats scissors.
    Rock,
    /// Beats rock.
    Paper,
    /// Beats paper.
    Scissors,
}

impl TryFrom<char> for Play {
    type Error = InvalidPlay;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value.to_ascii_lowercase() {
            'a' | 'x' => Self::Rock,
            'b' | 'y' => Self::Paper,
            'c' | 'z' => Self::Scissors,
            _ => return Err(InvalidPlay),
        })
    }
}

impl Play {
    /// Every play, so a search over them covers the rules exactly once.
    const ALL: [Self; 3] = [Self::Rock, Self::Paper, Self::Scissors];

    /// Points for throwing this shape: 1, 2 or 3, whatever the outcome.
    fn value(self) -> u32 {
        match self {
            Self::Rock => 1,
            Self::Paper => 2,
            Self::Scissors => 3,
        }
    }

    /// How this play fares against `other`.
    fn against(self, other: Play) -> GameResult {
        match (self, other) {
            (Self::Rock, Self::Paper)
            | (Self::Paper, Self::Scissors)
            | (Self::Scissors, Self::Rock) => GameResult::Loss,
            (Self::Rock, Self::Rock)
            | (Self::Paper, Self::Paper)
            | (Self::Scissors, Self::Scissors) => GameResult::Draw,
            (Self::Rock, Self::Scissors)
            | (Self::Paper, Self::Rock)
            | (Self::Scissors, Self::Paper) => GameResult::Win,
        }
    }
}

/// Why the second column, read as a result, gives no play.
#[derive(Debug, Error)]
pub(super) enum InvalidGameResult {
    /// The letter is not `X`, `Y` or `Z`.
    #[error("expected a result, `x`, `y` or `z`")]
    Letter,
    /// No play ends this way, which the rules in [`Play::against`] rule out.
    #[error("no play gives that result")]
    NoPlay,
}

/// How a round ends for the player. `X` is a loss, `Y` a draw, `Z` a win.
#[derive(Debug, Clone, Copy, PartialEq)]
enum GameResult {
    /// Worth 0.
    Loss,
    /// Worth 3.
    Draw,
    /// Worth 6.
    Win,
}

impl TryFrom<char> for GameResult {
    type Error = InvalidGameResult;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value.to_ascii_lowercase() {
            'x' => Self::Loss,
            'y' => Self::Draw,
            'z' => Self::Win,
            _ => return Err(InvalidGameResult::Letter),
        })
    }
}

impl GameResult {
    /// Points the outcome adds on top of the shape's.
    fn value(self) -> u32 {
        match self {
            Self::Loss => 0,
            Self::Draw => 3,
            Self::Win => 6,
        }
    }

    /// The play that ends this way against `other`, found by trying every
    /// play through [`Play::against`].
    fn against(self, other: Play) -> Option<Play> {
        Play::ALL
            .into_iter()
            .find(|play| play.against(other) == self)
    }
}

/// Why a strategy guide line failed to parse.
#[derive(Debug, Error)]
pub(super) enum InvalidGame {
    /// No whitespace splits the line into columns.
    #[error("expected two columns separated by whitespace")]
    MissingSeparator,
    /// The first column is empty or longer than one character.
    #[error("expected one character in the first column")]
    MalformedOpponent,
    /// The second column is empty or longer than one character.
    #[error("expected one character in the second column")]
    MalformedOther,
    /// The first column is one character but not a play.
    #[error(transparent)]
    Opponent(#[from] InvalidPlay),
}

/// A line read only as far as it can be without knowing which puzzle part it is.
///
/// The first column is always the opponent's play. The second is a letter whose
/// meaning changes between the parts, so it stays a `char` until asked for.
#[derive(Debug, Clone, Copy)]
pub(super) struct RawGame {
    /// The first column.
    opponent: Play,
    /// The second column as written, case kept. Only checked when a part reads it.
    other: char,
}

impl FromStr for RawGame {
    type Err = InvalidGame;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (opponent, other) = value
            .split_once(char::is_whitespace)
            .ok_or(InvalidGame::MissingSeparator)?;
        let mut others = other.trim().chars();
        let (Some(other), None) = (others.next(), others.next()) else {
            return Err(InvalidGame::MalformedOther);
        };
        let mut opponents = opponent.trim().chars();
        let (Some(opponent), None) = (opponents.next(), opponents.next()) else {
            return Err(InvalidGame::MalformedOpponent);
        };
        Ok(Self {
            opponent: Play::try_from(opponent)?,
            other,
        })
    }
}

impl RawGame {
    /// Reads the second column as the play to make.
    ///
    /// # Errors
    ///
    /// [`InvalidPlay`] if the second column is not `X`, `Y` or `Z`.
    pub(super) fn to_game_by_play(self) -> Result<Game, InvalidPlay> {
        let player = Play::try_from(self.other)?;
        Ok(Game {
            player,
            result: player.against(self.opponent),
        })
    }

    /// Reads the second column as the result to aim for.
    ///
    /// # Errors
    ///
    /// [`InvalidGameResult::Letter`] if the second column is not `X`, `Y` or
    /// `Z`, and [`InvalidGameResult::NoPlay`] if no play gives that result.
    pub(super) fn to_game_by_result(self) -> Result<Game, InvalidGameResult> {
        let result = GameResult::try_from(self.other)?;
        let player = result
            .against(self.opponent)
            .ok_or(InvalidGameResult::NoPlay)?;
        Ok(Game { player, result })
    }
}

/// A round with both the player's shape and its outcome known, so it can be scored.
#[derive(Debug, Clone, Copy)]
pub(super) struct Game {
    /// The shape the player throws.
    player: Play,
    /// How the round ends for the player.
    result: GameResult,
}

impl Game {
    /// The shape's points plus the outcome's, from 1 to 9.
    pub(super) fn player_score(self) -> u32 {
        self.player.value().saturating_add(self.result.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_try_from_char_ok() {
        assert_eq!(Play::try_from('a').unwrap(), Play::Rock);
        assert_eq!(Play::try_from('X').unwrap(), Play::Rock);
        assert_eq!(Play::try_from('b').unwrap(), Play::Paper);
        assert_eq!(Play::try_from('Y').unwrap(), Play::Paper);
        assert_eq!(Play::try_from('c').unwrap(), Play::Scissors);
        assert_eq!(Play::try_from('Z').unwrap(), Play::Scissors);
        assert!(Play::try_from('f').is_err());
    }

    #[test]
    fn game_result_try_from_char_ok() {
        assert_eq!(GameResult::try_from('x').unwrap(), GameResult::Loss);
        assert_eq!(GameResult::try_from('Y').unwrap(), GameResult::Draw);
        assert_eq!(GameResult::try_from('z').unwrap(), GameResult::Win);
        assert!(GameResult::try_from('a').is_err());
    }

    #[test]
    fn play_against_is_the_usual_rules() {
        assert_eq!(Play::Rock.against(Play::Scissors), GameResult::Win);
        assert_eq!(Play::Rock.against(Play::Paper), GameResult::Loss);
        assert_eq!(Play::Rock.against(Play::Rock), GameResult::Draw);
    }

    /// Every result has a play against every opponent, and it gives that result.
    #[test]
    fn game_result_against_inverts_play_against() {
        for opponent in Play::ALL {
            for result in [GameResult::Loss, GameResult::Draw, GameResult::Win] {
                let play = result.against(opponent).unwrap();
                assert_eq!(play.against(opponent), result);
            }
        }
    }

    #[test]
    fn raw_game_keeps_the_second_column_unread() {
        let raw = "A Y".parse::<RawGame>().unwrap();
        assert_eq!(raw.opponent, Play::Rock);
        assert_eq!(raw.other, 'Y');
    }

    #[test]
    fn raw_game_from_str_err() {
        assert!(matches!(
            "AY".parse::<RawGame>(),
            Err(InvalidGame::MissingSeparator)
        ));
        assert!(matches!(
            "AA Y".parse::<RawGame>(),
            Err(InvalidGame::MalformedOpponent)
        ));
        assert!(matches!(
            "A YY".parse::<RawGame>(),
            Err(InvalidGame::MalformedOther)
        ));
        assert!(matches!(
            "F Y".parse::<RawGame>(),
            Err(InvalidGame::Opponent(_))
        ));
    }

    /// The worked example from the puzzle, read both ways.
    #[test]
    fn the_example_scores_15_then_12() {
        let raws: Vec<RawGame> = ["A Y", "B X", "C Z"]
            .iter()
            .map(|l| l.parse::<RawGame>().unwrap())
            .collect();
        let as_player: u32 = raws
            .iter()
            .map(|r| r.to_game_by_play().unwrap().player_score())
            .sum();
        let as_result: u32 = raws
            .iter()
            .map(|r| r.to_game_by_result().unwrap().player_score())
            .sum();
        assert_eq!(as_player, 15);
        assert_eq!(as_result, 12);
    }
}
