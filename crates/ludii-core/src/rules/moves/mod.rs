//! Rules that generate moves.

mod capture;
mod choose;
mod each;
mod from_to;
mod hop;
mod leap;
mod logic;
mod need;
mod parts;
mod place;
mod satisfy;
mod set;
mod slide;
mod sow;
mod step;
mod travel;

use std::sync::Arc;

use capture::Capture;
use choose::Choice;
use each::Each;
use logic::Logic;
use need::Need;
pub(super) use need::Rests;
use place::Placing;
pub(crate) use satisfy::Satisfy;
use set::Setting;
use travel::Travel;

use super::traces::leaves_traces_inside;
use super::watch::{Watch, Watched};
use super::{Build, Builder, Context, Int, Result};
use crate::language::{Arg, Call};
use crate::play::{Action, Effect, Move};
use crate::site::{OFF, SiteType};

/// A rule that generates moves, and what follows from each of them.
#[derive(Clone, Debug)]
pub struct Moves {
    kind: Kind,
    /// Whether the moves are what a player chooses, not what follows from a choice.
    chosen: bool,
    then: Option<Arc<Then>>,
    /// Counts how often there were any.
    watch: Watch,
    /// Whether something inside leaves traces, so that nothing of it can be passed over.
    traces: bool,
}

#[derive(Clone, Debug)]
enum Kind {
    /// Combines other rules.
    Logic(Box<Logic>),
    /// Applies another rule to each of several things.
    Each(Box<Each>),
    /// Lets only some moves of other rules through.
    Need(Box<Need>),
    /// Takes pieces from one site to another.
    Travel(Box<Travel>),
    /// Does something to the pieces around the end of a move.
    Capture(Box<Capture>),
    /// Fills in part of a deduction puzzle.
    Satisfy(Box<Satisfy>),
    /// Puts pieces down, takes them away or changes what they are.
    Placing(Box<Placing>),
    /// Changes numbers.
    Setting(Box<Setting>),
    /// Leaves the pieces alone.
    Choice(Box<Choice>),
    /// Does nothing.
    Pass,
    /// Moves that were worked out beforehand.
    Made(Vec<Move>),
}

impl Kind {
    /// Whether Java forgets what should follow from the rule, or the rule deals with it itself.
    fn drops_then(&self) -> bool {
        match self {
            Self::Placing(placing) => matches!(**placing, Placing::Add(_) | Placing::Claim(_)),
            Self::Setting(setting) => setting.drops_then(),
            Self::Each(each) => each.drops_then(),
            Self::Need(need) => need.drops_then(),
            Self::Capture(capture) => capture.drops_then(),
            Self::Choice(choice) => matches!(**choice, Choice::Note { .. }),
            _ => false,
        }
    }
}

/// Why Java goes through moves one by one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Purpose {
    /// To list them all.
    List,
    /// To see if there is any that the rules allow. It then leaves out what follows from a choice
    /// between rules.
    Probe,
    /// To see if any goes to this site. The others may be left out.
    Reach(i32),
}

impl Purpose {
    /// The site that matters, if there is only one.
    fn only(self) -> Option<i32> {
        match self {
            Self::Reach(target) => Some(target),
            Self::List | Self::Probe => None,
        }
    }
}

/// Adds what follows to every move, as often as the list has it.
fn attach(moves: &mut [Move], then: Option<&Arc<Then>>) {
    let Some(then) = then else { return };
    for m in moves {
        (0..m.copies).for_each(|_| m.then.push(then.clone()));
    }
}

/// What follows from a move, once it has been made.
#[derive(Clone, Debug)]
pub struct Then {
    /// Generated after the move, and then all made.
    pub moves: Moves,
    /// Whether to wait until everyone has moved, when players move at the same time.
    pub after_everyone: bool,
}

/// A rule is only equal to itself, but moves that have been worked out are equal if they do the same.
impl PartialEq for Then {
    fn eq(&self, other: &Self) -> bool {
        match (&self.moves.kind, &other.moves.kind) {
            (Kind::Made(moves), Kind::Made(others)) => {
                moves == others && self.after_everyone == other.after_everyone
            }
            _ => std::ptr::eq(self, other),
        }
    }
}

impl Moves {
    /// The rule that takes away the piece on a site, as a consequence.
    fn removal(kind: SiteType, site: Int) -> Self {
        let remove = Placing::Remove(place::Remove::one(kind, site));
        Self::follows(Kind::Placing(remove.into()))
    }

    /// The moves of this rule, and then those of another.
    pub(crate) fn or(self, other: Self) -> Self {
        Self::follows(Kind::Logic(Logic::Each(vec![self, other]).into()))
    }

    /// A rule for moves that have been worked out already.
    pub(crate) fn made(moves: Vec<Move>) -> Self {
        Self::follows(Kind::Made(moves))
    }

    /// A rule that no author wrote. Nothing follows from its moves.
    fn follows(kind: Kind) -> Self {
        Self { kind, chosen: false, then: None, watch: Watch::default(), traces: false }
    }

    /// The kind of site along whose lines every move of the rule goes, from the site in `(from)`,
    /// if there is one. The rule can be passed over for sites that are not in line.
    fn lines(&self) -> Option<SiteType> {
        match &self.kind {
            _ if self.traces => None,
            Kind::Travel(travel) => travel.lines(),
            Kind::Logic(logic) => logic.lines(),
            _ => None,
        }
    }

    /// Whether every move goes to the site in `(to)`, in a game without large pieces. The rule can
    /// be passed over for other sites.
    fn ends_at_to(&self) -> bool {
        match &self.kind {
            _ if self.traces => false,
            Kind::Travel(travel) => travel.ends_at_to(),
            Kind::Logic(logic) => logic.ends_at_to(),
            _ => false,
        }
    }

    /// Whether some move of [`Self::generate`] goes to a site. It can stop at the first one.
    pub(super) fn leads_to(&self, target: i32, ctx: &mut Context<'_>) -> bool {
        self.any(Purpose::Reach(target), ctx, &mut |m, _| m.to == target)
    }

    /// Whether the moves have been worked out already.
    pub(crate) fn are_made(&self) -> bool {
        matches!(self.kind, Kind::Made(_))
    }

    /// The constraints of the rule, if it is `(satisfy ...)`.
    pub(crate) fn satisfy(&self) -> Option<&Satisfy> {
        match &self.kind {
            Kind::Satisfy(satisfy) => Some(satisfy),
            _ => None,
        }
    }

    /// The moves that the rule allows now, in Java's order.
    pub fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        if !ctx.budget.spend(1) {
            return vec![];
        }
        let before = ctx.budget.kept();
        let mut moves = match &self.kind {
            Kind::Logic(logic) => logic.generate(ctx),
            Kind::Each(each) => each.generate(ctx),
            Kind::Need(need) => need.generate(ctx),
            Kind::Travel(travel) => travel.generate(self.chosen, None, ctx),
            Kind::Capture(capture) => capture.generate(self.chosen, ctx),
            Kind::Satisfy(satisfy) => satisfy.generate(ctx),
            Kind::Placing(placing) => placing.generate(self.chosen, ctx),
            Kind::Setting(setting) => setting.generate(self.chosen, ctx),
            Kind::Choice(choice) => choice.generate(self.chosen, ctx),
            Kind::Made(moves) => moves.clone(),
            Kind::Pass => {
                let effect = Effect::Pass { forced: false };
                let pass = Move::new(Action { effect, decision: self.chosen });
                vec![Move { from: OFF, to: OFF, mover: ctx.mover(), ..pass }]
            }
        };
        if !ctx.budget.keep_up_to(before + moves.len()) {
            return vec![];
        }
        attach(&mut moves, self.then.as_ref());
        self.watch.note(!moves.is_empty());
        moves
    }

    /// Whether some move of this rule passes a test. It can stop before it has generated all moves.
    fn any(
        &self,
        purpose: Purpose,
        ctx: &mut Context<'_>,
        test: &mut dyn FnMut(&Move, &mut Context<'_>) -> bool,
    ) -> bool {
        let is_choice = matches!(&self.kind, Kind::Logic(logic) if logic.is_lazy());
        let is_lazy = is_choice || matches!(self.kind, Kind::Each(_) | Kind::Need(_));
        if is_lazy {
            self.watch.note(false);
        }
        let then = self.then.as_ref().filter(|_| purpose != Purpose::Probe || !is_choice);
        ctx.budget.passing(|| {
            let mut with_then = |m: &Move, ctx: &mut Context<'_>| {
                self.watch.note_effect();
                let Some(then) = then else { return test(m, ctx) };
                let mut m = m.clone();
                m.then.push(then.clone());
                test(&m, ctx)
            };
            match &self.kind {
                Kind::Logic(logic) if is_choice => logic.any(purpose, ctx, &mut with_then),
                Kind::Each(each) => each.any(purpose, ctx, &mut with_then),
                Kind::Need(need) => need.any(purpose, ctx, &mut with_then),
                _ => self.moves_for(purpose, ctx).iter().any(|m| test(m, ctx)),
            }
        })
    }

    /// The moves of the rule, or those that matter.
    fn moves_for(&self, purpose: Purpose, ctx: &mut Context<'_>) -> Vec<Move> {
        match purpose.only() {
            Some(target) => self.moves_to(target, ctx),
            None => self.generate(ctx),
        }
    }

    /// Whether some move passes a test, when each is only tested once the next one has been found.
    fn any_after_next(
        &self,
        purpose: Purpose,
        ctx: &mut Context<'_>,
        test: &mut dyn FnMut(&Move, &mut Context<'_>) -> bool,
    ) -> bool {
        let mut last: Option<Move> = None;
        let found = self.any(purpose, ctx, &mut |m, ctx| {
            last.replace(m.clone()).is_some_and(|m| test(&m, ctx))
        });
        found || last.is_some_and(|m| test(&m, ctx))
    }

    /// Whether some move of this rule goes to a site, as Java asks it to find threats.
    pub fn can_move_to(&self, target: i32, ctx: &mut Context<'_>) -> bool {
        ctx.budget.passing(|| match &self.kind {
            Kind::Logic(logic) if logic.is_lazy() => logic.can_move_to(target, ctx),
            Kind::Need(need) if need.is_do() => need.can_move_to(target, ctx),
            Kind::Placing(placing) if let Some(site) = placing.promoted(ctx) => site == target,
            Kind::Each(each) => each.can_move_to(target, ctx),
            // Java says that these reach no site, though their moves name one.
            Kind::Setting(setting) if matches!(**setting, Setting::Rotation(_)) => false,
            Kind::Choice(choice) if matches!(**choice, Choice::SwapPieces(..)) => false,
            _ => self.moves_to(target, ctx).iter().any(|m| m.to == target),
        })
    }

    /// The moves of [`Self::generate`] that go to a site, in its order and complete. Moves to other
    /// sites may be among them.
    pub(super) fn moves_to(&self, target: i32, ctx: &mut Context<'_>) -> Vec<Move> {
        let there = |mut moves: Vec<Move>| {
            moves.retain(|m| m.to == target);
            moves
        };
        let wanted = ctx.rehearse(|ctx| there(self.generate(ctx)));
        let mut moves = match &self.kind {
            // A rule that leaves traces has to be carried out for every site.
            Kind::Travel(_) | Kind::Each(_) if self.traces => return self.generate(ctx),
            Kind::Travel(travel) if ctx.budget.spend(1) => {
                travel.generate(self.chosen, Some(target), ctx)
            }
            Kind::Logic(logic) if logic.is_lazy() && ctx.budget.spend(1) => {
                logic.moves_to(target, ctx)
            }
            Kind::Each(each) if each.is_direction() && ctx.budget.spend(1) => {
                each.moves_to(target, ctx)
            }
            _ => return self.generate(ctx),
        };
        attach(&mut moves, self.then.as_ref());
        debug_assert!(ctx.is_as_rehearsed(wanted, &there(moves.clone())), "moves to {target}");
        moves
    }

    /// Whether there is any move that the rules for every move allow.
    pub fn can_move(&self, ctx: &mut Context<'_>) -> bool {
        if let Kind::Logic(logic) = &self.kind
            && let Some(rule) = logic.chosen(ctx)
        {
            return rule.is_some_and(|rule| rule.can_move(ctx));
        }
        if let Kind::Need(need) = &self.kind
            && let Some(answer) = need.can_move(ctx)
        {
            return answer;
        }
        // Java never counts sending a note as a move.
        if let Kind::Choice(choice) = &self.kind
            && matches!(**choice, Choice::Note { .. })
        {
            return false;
        }
        let game = ctx.game;
        self.any(Purpose::Probe, ctx, &mut |m, ctx| game.allows(m, ctx))
    }
}

impl Build for Moves {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        Self::from_call(arg.call().ok_or_else(|| b.unexpected(arg, "a rule for moves"))?, b)
    }
}

impl Moves {
    /// Builds a rule from its text.
    pub(crate) fn from_call(call: &Call, b: &Builder<'_>) -> Result<Self> {
        // Java numbers the votes and proposals in what follows before those of the rule.
        let then = then(call, b)?;
        let chosen = call.name() == "Move";
        let package = call.package().trim_start_matches("game.rules.play.moves.nonDecision.");
        let kind = if package == "operators.logical" || call.name() == "Apply" {
            Kind::Logic(logic::build(call, b)?.into())
        } else if package == "operators.foreach" {
            Kind::Each(each::build(call, b)?.into())
        } else if package.starts_with("effect.requirement") {
            Kind::Need(need::build(call, b)?.into())
        } else if let Some(travel) = travel::build(call, b)? {
            Kind::Travel(travel.into())
        } else if matches!(
            call.name(),
            "Attract" | "Custodial" | "Directional" | "Enclose" | "Intervene" | "Push" | "Surround"
        ) {
            Kind::Capture(capture::build(call, b)?.into())
        } else if call.name() == "Satisfy" {
            Kind::Satisfy(satisfy::build(call, b)?.into())
        } else if let Some(placing) = place::build(call, b)? {
            Kind::Placing(placing.into())
        } else if let Some(setting) = set::build(call, b)? {
            Kind::Setting(setting.into())
        } else if let Some(choice) = choose::build(call, b)? {
            Kind::Choice(choice.into())
        } else if call.name() == "Pass" || chosen && call.word() == "Pass" {
            Kind::Pass
        } else {
            return Err(b.unsupported(call));
        };
        let then = then.filter(|_| !kind.drops_then());
        let traces = leaves_traces_inside(call, b.traces);
        Ok(Self { kind, chosen, then, watch: b.probes.watch(call.span, Watched::Moves), traces })
    }
}

fn then(call: &Call, b: &Builder<'_>) -> Result<Option<Arc<Then>>> {
    if call.has_parameter("then") { b.args(call).get("then") } else { Ok(None) }
}

impl Build for Arc<Then> {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let Arg::Call(call) = arg else {
            return Err(b.unexpected(arg, "(then ...)"));
        };
        let args = b.args(call);
        let after_everyone = args.or("applyAfterAllMoves", false)?;
        Ok(Self::new(Then { moves: args.get("moves")?, after_everyone }))
    }
}
