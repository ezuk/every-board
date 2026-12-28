//! A check for builds with debug assertions: rules may take a short way to an answer only if nobody
//! can tell afterwards.

use super::{Context, Vars};
use crate::chance::Later;
use crate::play::Play;

/// What came of doing something the long way, on a copy of the game.
pub(crate) struct Rehearsal<T> {
    done: T,
    play: Play,
    left: Left,
}

/// What rules can see afterwards, apart from the position.
#[derive(PartialEq)]
struct Left {
    vars: Vars,
    /// The next random number, where chance plays a part. Those that are drawn while looking for a
    /// threat go nowhere. A look at a move shares its numbers, so asking for one uses it up.
    next: Option<f64>,
}

impl Context<'_> {
    /// In a build that checks itself, does something the long way. Nothing is changed or counted.
    pub(crate) fn rehearse<T>(
        &self,
        work: impl FnOnce(&mut Context<'_>) -> T,
    ) -> Option<Rehearsal<T>> {
        if !cfg!(debug_assertions) || self.vars.unrehearsed {
            return None;
        }
        let (game, budget, mut play) = (self.game, self.budget, self.play.clone());
        let chance = &mut Later::new(&*self.chance);
        let vars = Vars { unrehearsed: true, ..self.vars.without_what_is_known() };
        let mut long = Context { game, play: &mut play, chance, budget, vars };
        let done = budget.passing(|| budget.to_keep(|| work(&mut long)));
        let left = long.left();
        Some(Rehearsal { done, play, left })
    }

    /// Whether something came out as it was rehearsed. Nobody can tell once work had to stop.
    pub(crate) fn is_as_rehearsed<T: PartialEq>(
        &self,
        rehearsed: Option<Rehearsal<T>>,
        done: &T,
    ) -> bool {
        self.budget.is_spent()
            || rehearsed.is_none_or(|long| {
                long.done == *done && long.play == *self.play && long.left == self.left()
            })
    }

    fn left(&self) -> Left {
        let draws = self.game.random && !self.vars.testing_threats;
        Left {
            vars: Vars { unrehearsed: false, ..self.vars.without_what_is_known() },
            next: draws.then(|| self.chance.fork().unit()),
        }
    }
}
