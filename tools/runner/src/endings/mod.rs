//! The endings that the recordings miss, and the extra plays that show them.
//!
//! A game whose recordings never show a winner needs a play that a player wins, or all of them
//! together. Any other game whose recordings never end naturally needs one that does. A deduction
//! puzzle has no recordings of random play and needs two solved plays of every choice, with wrong
//! turns on the way. Java has made each of these plays, which `fixtures/endings` keeps.
//! `fixtures/endings.tsv` says why others are not there.

mod kept;
mod play;
mod puzzle;
mod search;
mod table;
mod taste;
mod ways;
mod whole;

use std::collections::BTreeSet;

use ludii_core::text::Library;

use play::{End, Play};

use crate::recording::{self, Recording};
use crate::{pack, reference, suite};

pub(crate) use kept::{again, keep};
pub(crate) use puzzle::solved;
pub(crate) use search::find;
pub(crate) use whole::whole;

/// Where the kept plays are.
const KEPT: &str = "fixtures/endings";

/// What is known about the endings without a play.
const MISSING: &str = "fixtures/endings.tsv";

/// The ending that a game's recordings miss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Need {
    /// A play that a player wins.
    Winner,
    /// A play that ends by the rules, not by a limit.
    NaturalEnd,
    /// Two different solved plays of each choice of a puzzle.
    Solved,
}

/// What stands in `fixtures/endings.tsv` about an ending without a play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    /// The rules leave no way to it, for the reason that is given.
    CannotHappen,
    /// The game is so small that we can come to every position, and no line has it.
    EveryPosition,
    /// Nobody has found it yet.
    Open,
}

impl Need {
    /// What the recordings of a game leave out, if anything.
    fn of(game: &str) -> Result<Option<Self>, String> {
        let paths = recording::paths(game).into_iter().filter(|path| recording::is_random(path));
        let recordings = paths.map(|path| recording::load(&path)).collect::<Result<Vec<_>, _>>()?;
        Ok(Self::beside(&recordings))
    }

    /// What these recordings of random play leave out.
    fn beside(recordings: &[Recording]) -> Option<Self> {
        let ends = || recordings.iter().map(|recording| recording.end.as_ref());
        if recordings.is_empty() {
            Some(Self::Solved)
        } else if ends().all(|end| end.is_none_or(|(winner, _)| *winner <= 0)) {
            Some(Self::Winner)
        } else if ends().all(|end| end.is_none_or(|(_, how)| how != "NaturalEnd")) {
            Some(Self::NaturalEnd)
        } else {
            None
        }
    }

    /// Whether an ending is the one that is needed.
    fn is_met(self, end: &End) -> bool {
        match self {
            Self::Winner | Self::Solved => end.is_won(),
            Self::NaturalEnd => end.how == "NaturalEnd",
        }
    }

    /// The options or rulesets that need a play of their own.
    fn choices(self, game: &str) -> Result<Vec<String>, String> {
        match self {
            Self::Winner | Self::NaturalEnd => Ok(vec!["default".into()]),
            Self::Solved => choices(game),
        }
    }

    /// How many different plays each choice needs.
    fn plays(self) -> usize {
        match self {
            Self::Winner | Self::NaturalEnd => 1,
            Self::Solved => 2,
        }
    }

    /// Whether there are as many different plays of a choice with this ending as it needs.
    fn is_shown(self, choice: &str, plays: &[Play]) -> bool {
        let of_choice = plays.iter().filter(|play| play.choice == choice);
        let with_ending = of_choice.filter(|play| self.is_met(&play.end));
        let lines = with_ending.map(|play| play.turns.iter().map(|turn| &turn.choices).collect());
        lines.collect::<BTreeSet<Vec<_>>>().len() >= self.plays()
    }

    /// Says why a choice of a game does not count, if it does not.
    fn settled(self, choice: &str, plays: &[Play], verdict: Option<Verdict>) -> Result<(), String> {
        let is_default = choice == "default";
        match (self.is_shown(choice, plays), verdict) {
            (true, None) | (false, Some(Verdict::CannotHappen)) => Ok(()),
            (true, Some(_)) => Err(format!("{MISSING} has a row for {choice} too many")),
            // Only the game as it is by default is small enough to come to every position.
            (false, Some(Verdict::EveryPosition)) if is_default => Ok(()),
            // The game counts by its default, so another choice may still be open.
            (false, Some(Verdict::Open)) if !is_default => Ok(()),
            (false, _) => Err(self.problem(choice)),
        }
    }

    fn problem(self, choice: &str) -> String {
        match self {
            Self::Winner => "No recording and no other play shows a winner".into(),
            Self::NaturalEnd => "No recording and no other play ends by the rules".into(),
            Self::Solved => format!("There are no two solved plays with mistakes ({choice})"),
        }
    }
}

/// `default`, and every option and ruleset that makes another game.
fn choices(game: &str) -> Result<Vec<String>, String> {
    let rows = reference::rows(&reference::root().join("fixtures/inventory.tsv"))?;
    let choice = |row: &Vec<String>| match &row[..] {
        [name, kind, ..] if name == game && kind == "game" => Some("default".into()),
        [name, kind, label, remark] if name == game && remark.is_empty() => {
            Some(format!("{kind} {label}"))
        }
        _ => None,
    };
    Ok(rows.iter().filter_map(choice).collect())
}

/// What is known about a choice of a game that has no play. A row needs a reason to count.
fn verdict(game: &str, choice: &str) -> Result<Option<Verdict>, String> {
    let rows = reference::rows(&reference::root().join(MISSING))?;
    let row = rows.iter().find(|row| row.starts_with(&[game.into(), choice.into()]));
    let Some(row) = row else { return Ok(None) };
    match &row[2..] {
        [verdict, reason] if !reason.is_empty() => match verdict.as_str() {
            "cannot happen" => Ok(Some(Verdict::CannotHappen)),
            "every position played" => Ok(Some(Verdict::EveryPosition)),
            "open" => Ok(Some(Verdict::Open)),
            _ => Err(format!("{MISSING} has an unknown word: {verdict}")),
        },
        _ => Err(format!("{MISSING} gives no reason for {game}")),
    }
}

/// Checks that a game has the ending its recordings miss: every kept play comes out as Java's did, and
/// there are as many as the game needs, or it is known that there can be none.
pub(crate) fn required(game: &str, library: &Library) -> Result<(), String> {
    let Some(need) = Need::of(game)? else { return Ok(()) };
    let plays = kept::replayed(game, library)?;
    for choice in need.choices(game)? {
        let verdict = verdict(game, &choice)?;
        need.settled(&choice, &plays, verdict)?;
        if verdict == Some(Verdict::EveryPosition) {
            whole::cannot_happen(game, library)?;
        }
    }
    Ok(())
}

/// Checks the games whose recordings miss an ending, or those with one of these texts in their name.
pub(crate) fn check(wanted: &[&str]) -> Result<bool, String> {
    let (mut games, library) = (reference::games()?, pack::library()?);
    games.retain(|game| wanted.is_empty() || wanted.iter().any(|text| game.contains(text)));
    games.retain(|game| !matches!(Need::of(game), Ok(None)));
    suite::run("endings", &games, Clone::clone, |game| required(game, &library))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A play of ten turns that Java made, which the first player wins.
    const PLAY: &str = "experimental/Rabbit Warrens/default.txt";

    fn kept_text() -> String {
        reference::read(&reference::root().join(KEPT).join(PLAY)).unwrap()
    }

    /// The text without the lines at these places.
    fn without(text: &str, gone: impl Fn(usize, &str) -> bool) -> String {
        let kept = text.lines().enumerate().filter(|(at, line)| !gone(*at, line));
        kept.map(|(_, line)| format!("{line}\n")).collect()
    }

    #[test]
    fn a_damaged_play_does_not_come_out_the_same() {
        let text = kept_text();
        let last_turn = text.lines().rfind(|line| line.starts_with("turn=")).unwrap();
        let play = Play::read(&text).unwrap();
        let game = play.build(&pack::library().unwrap()).unwrap();
        play.replay(&game).unwrap();
        let middle = 4 + play.turns.len() / 2;
        let damaged = [
            without(&text, |_, line| line == last_turn),
            without(&text, |at, line| at >= middle && line.starts_with("turn=")),
            without(&text, |at, _| at == middle),
            without(&text, |_, line| line.starts_with("winner=")),
            without(&text, |_, line| line.starts_with("rng_after=")),
            text.replace(last_turn, &format!("{last_turn}\n{last_turn}")),
            text.replace("winner=1", "winner=2"),
            text.replace("NaturalEnd", "MoveLimit"),
        ];
        for text in damaged {
            assert_ne!(text, kept_text());
            let play = Play::read(&text).unwrap();
            assert!(play.replay(&game).is_err(), "it still counts as\n{text}");
        }
    }

    #[test]
    fn a_choice_counts_with_its_plays_or_a_proof() {
        let won = Play::read(&kept_text()).unwrap();
        let ending = |ranks: &str| {
            let text = kept_text().replace("winner=1", "winner=0");
            Play::read(&text.replace("rankings=1,2", ranks)).unwrap()
        };
        let drawn = ending("rankings=1.5,1.5");
        let won_by_all = ending("rankings=1,1");
        let mut other = won.clone();
        other.turns.pop();
        let settled = |need: Need, plays: &[&Play], verdict| {
            let plays: Vec<_> = plays.iter().copied().cloned().collect();
            need.settled("default", &plays, verdict).is_ok()
        };
        assert!(settled(Need::Winner, &[&won], None));
        assert!(settled(Need::Winner, &[&won_by_all], None));
        assert!(settled(Need::NaturalEnd, &[&drawn], None));
        assert!(settled(Need::Solved, &[&won, &other], None));
        assert!(settled(Need::Winner, &[], Some(Verdict::CannotHappen)));
        assert!(settled(Need::Winner, &[], Some(Verdict::EveryPosition)));

        assert!(!settled(Need::Winner, &[], None));
        assert!(!settled(Need::Winner, &[], Some(Verdict::Open)));
        assert!(!settled(Need::Winner, &[&drawn], None));
        assert!(!settled(Need::Solved, &[&won, &won], None));
        // A proof that something cannot happen is wrong when there is a play of it.
        assert!(!settled(Need::Winner, &[&won], Some(Verdict::CannotHappen)));
        assert!(Need::Winner.settled("option Other", &[won], None).is_err());
    }
}
