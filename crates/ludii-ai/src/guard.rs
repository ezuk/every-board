//! Looking one move ahead with certainty: a win at once is taken, and a move that lets an opponent
//! win at once is marked, like one that the rules cannot carry out.

use ludii_core::game::MatchTrial;
use ludii_core::rules::Mode;

use crate::ply::Plies;
use crate::root::Root;
use crate::tree::Tree;
use crate::worth;

/// How often a move is tried where luck or hidden pieces have a say.
const SAMPLES: u8 = 4;

/// What the tries of one move have shown so far.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    tries: u8,
    won: u8,
    lost: u8,
}

/// A move whose replies are being looked at.
#[derive(Clone, Debug)]
struct Look {
    choice: usize,
    after: MatchTrial,
    /// The next reply.
    reply: usize,
    /// The most pieces that a reply takes.
    lost: i32,
}

/// Which moves of the position have been looked at, and what was found.
#[derive(Clone, Debug, Default)]
pub(crate) struct Guard {
    /// The next move to try for a win.
    next: usize,
    seen: Seen,
    winning: Option<usize>,
    /// The moves whose replies still have to be looked at.
    open: Vec<usize>,
    looking: Option<Look>,
    /// The moves to avoid.
    exposed: Vec<usize>,
    /// For each move that was tried, how many pieces it takes. Once its replies have been looked at,
    /// less what the worst of them takes.
    gains: Vec<i32>,
    /// How much more work has gone into replies than into the tree since the moves were tried.
    ahead: i64,
}

impl Guard {
    pub(crate) fn has_won(&self) -> bool {
        self.winning.is_some()
    }

    pub(crate) fn winning(&self) -> Option<usize> {
        self.winning
    }

    pub(crate) fn is_unsafe(&self, choice: usize) -> bool {
        self.exposed.contains(&choice)
    }

    /// How many pieces a move wins, or loses if it is less than 0, as far as it is known.
    pub(crate) fn gain(&self, choice: usize) -> i32 {
        self.gains.get(choice).copied().unwrap_or(0)
    }

    /// Counts work that went into the tree.
    pub(crate) fn let_tree_work(&mut self, work: u64) {
        self.ahead = self.ahead.saturating_sub_unsigned(work);
    }

    /// Makes one move to find out more. `false` if there is nothing to do, or it is the turn of the
    /// tree, which gets half of the work.
    pub(crate) fn step(&mut self, plies: &mut Plies<'_>, root: &Root<'_>, tree: &Tree) -> bool {
        let game = plies.game.game(root.trial);
        if game.mode == Mode::Simultaneous || crate::walk::is_puzzle(game) {
            return false;
        }
        if self.next < root.ids.len() {
            self.try_to_win(plies, root);
            return true;
        }
        if self.ahead > 0 || self.looking.is_none() && self.open.is_empty() {
            return false;
        }
        let before = plies.spent();
        self.try_a_reply(plies, root, tree);
        self.ahead = self.ahead.saturating_add_unsigned(plies.spent() - before);
        true
    }

    /// Makes the next move to see whether it decides anything. Where dice or hidden pieces have
    /// a say, it is tried in several ways, and only what happens every time counts.
    fn try_to_win(&mut self, plies: &mut Plies<'_>, root: &Root<'_>) {
        let choice = self.next;
        let after = root.imagine(plies).and_then(|(mut world, both)| {
            let &[there, _] = both.iter().find(|&&[_, here]| here == choice)?;
            plies.make(&mut world, &[there]).then_some(world)
        });
        let Some(after) = after else {
            if !plies.is_cancelled() {
                // The rules cannot carry it out, or only in another position than the imagined one.
                if !root.hides && !plies.has_given_up() {
                    self.exposed.push(choice);
                }
                self.go_on(0);
            }
            return;
        };
        let certain = !root.hides && !plies.was_lucky();
        self.seen.tries += 1;
        self.seen.won += u8::from(worth::is_won(&after, root.seat));
        self.seen.lost += u8::from(worth::is_beaten(&after, root.seat));
        let Seen { tries, won, lost } = self.seen;
        if !certain && tries < SAMPLES && (won == tries || lost == tries) {
            return;
        }
        let [_, theirs] = worth::pieces(root.trial, root.seat);
        self.go_on(if certain { theirs - worth::pieces(&after, root.seat)[1] } else { 0 });
        if won == tries {
            self.winning = Some(choice);
        } else if lost == tries {
            self.exposed.push(choice);
        } else if certain
            && !after.legal().is_empty()
            && worth::are_opponents(&after, root.seat, worth::mover(&after))
        {
            self.open.push(choice);
        }
    }

    /// Goes on to the next move, after one that takes so many pieces.
    fn go_on(&mut self, gain: i32) {
        self.gains.push(gain);
        self.next += 1;
        self.seen = Seen::default();
    }

    /// Looks at replies to the best move among those not yet looked at.
    fn try_a_reply(&mut self, plies: &mut Plies<'_>, root: &Root<'_>, tree: &Tree) {
        let Some(look) = &mut self.looking else {
            return self.look_at_next(plies, root, tree);
        };
        let mut answered = look.after.clone();
        if plies.make(&mut answered, &[look.reply]) {
            if !plies.was_lucky() {
                if worth::is_beaten(&answered, root.seat) {
                    self.exposed.push(look.choice);
                    self.looking = None;
                    return;
                }
                let ours = |trial| worth::pieces(trial, root.seat)[0];
                look.lost = look.lost.max(ours(&look.after) - ours(&answered));
            }
        } else if plies.is_cancelled() {
            return;
        }
        look.reply += 1;
        if look.reply >= look.after.legal().len() {
            if let Some(gain) = self.gains.get_mut(look.choice) {
                *gain -= look.lost;
            }
            self.looking = None;
        }
    }

    /// Makes the best of the open moves, so that its replies can be looked at.
    fn look_at_next(&mut self, plies: &mut Plies<'_>, root: &Root<'_>, tree: &Tree) {
        let stats = tree.root_stats(&root.ids);
        plies.charge(root.ids.len() as u64);
        let rank = |at: usize| (stats[self.open[at]], self.gain(self.open[at]));
        let liked =
            (0..self.open.len()).reduce(|best, at| if rank(at) > rank(best) { at } else { best });
        let Some(at) = liked else { return };
        let choice = self.open[at];
        let mut after = root.trial.clone();
        if plies.make(&mut after, &[choice]) {
            self.looking = Some(Look { choice, after, reply: 0, lost: 0 });
        } else if plies.is_cancelled() {
            return;
        }
        self.open.swap_remove(at);
    }
}
