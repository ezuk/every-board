//! Rules that combine the moves of other rules.

use std::sync::Arc;

use super::{Moves, Purpose};
use crate::language::Call;
use crate::play::{Action, Move};
use crate::rules::{Bool, Builder, Context, Result};
use crate::site::SiteType;

/// A combination of rules for moves.
#[derive(Clone, Debug)]
pub(super) enum Logic {
    /// The moves of every rule, one rule after the other.
    Each(Vec<Moves>),
    /// The moves of one rule or another.
    If(Bool, Moves, Option<Moves>),
    /// One move that does everything the rule generates.
    Together(Moves),
    /// Every move of the first rule joined with every move of the second.
    Pairs(Moves, Moves),
    /// Each rule in turn, after the moves of the rules before it have been made.
    InTurn(Vec<Moves>),
}

impl Logic {
    /// Whether [`any`](Self::any) stops early, which matters when moves use up random numbers.
    pub(super) fn is_lazy(&self) -> bool {
        matches!(self, Self::Each(_) | Self::If(..))
    }

    /// For a choice between two rules, the rule that applies now.
    pub(super) fn chosen(&self, ctx: &mut Context<'_>) -> Option<Option<&Moves>> {
        match self {
            Self::If(test, yes, no) => Some(if test.eval(ctx) { Some(yes) } else { no.as_ref() }),
            _ => None,
        }
    }

    /// For the rules that [`is_lazy`](Self::is_lazy) accepts, whether one of them goes to a site.
    pub(super) fn can_move_to(&self, target: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Each(rules) => rules.iter().any(|rule| rule.can_move_to(target, ctx)),
            _ => match self.chosen(ctx).flatten() {
                Some(rule) => rule.can_move_to(target, ctx),
                None => false,
            },
        }
    }

    /// The rules that can apply, of those that [`is_lazy`](Self::is_lazy) accepts.
    fn branches(&self) -> impl Iterator<Item = &Moves> {
        let (all, other) = match self {
            Self::Each(rules) => (rules.as_slice(), None),
            Self::If(_, yes, no) => (std::slice::from_ref(yes), no.as_ref()),
            _ => (&[] as &[Moves], None),
        };
        all.iter().chain(other)
    }

    pub(super) fn lines(&self) -> Option<SiteType> {
        let mut lines = self.branches().map(Moves::lines);
        let first = lines.next()??;
        lines.all(|other| other == Some(first)).then_some(first)
    }

    pub(super) fn ends_at_to(&self) -> bool {
        self.is_lazy() && self.branches().all(Moves::ends_at_to)
    }

    /// [`Moves::moves_to`] for the rules that [`is_lazy`](Self::is_lazy) accepts.
    pub(super) fn moves_to(&self, target: i32, ctx: &mut Context<'_>) -> Vec<Move> {
        match self {
            Self::Each(rules) => rules.iter().flat_map(|rule| rule.moves_to(target, ctx)).collect(),
            _ => match self.chosen(ctx).flatten() {
                Some(rule) => rule.moves_to(target, ctx),
                None => vec![],
            },
        }
    }

    pub(super) fn any(
        &self,
        purpose: Purpose,
        ctx: &mut Context<'_>,
        test: &mut dyn FnMut(&Move, &mut Context<'_>) -> bool,
    ) -> bool {
        match self {
            Self::Each(rules) => rules.iter().any(|rule| rule.any(purpose, ctx, test)),
            Self::If(..) => match self.chosen(ctx).flatten() {
                Some(rule) => rule.any(purpose, ctx, test),
                None => false,
            },
            _ => self.generate(ctx).iter().any(|m| test(m, ctx)),
        }
    }

    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        match self {
            Self::Each(rules) => rules.iter().flat_map(|rule| rule.generate(ctx)).collect(),
            Self::If(..) => self.chosen(ctx).flatten().map_or(vec![], |rule| rule.generate(ctx)),
            Self::Together(rule) => {
                let mover = ctx.mover();
                together(rule.generate(ctx)).map(|m| Move { mover, ..m }).into_iter().collect()
            }
            Self::Pairs(first, second) => {
                let mut parts = |rule: &Moves| -> Vec<Action> {
                    rule.generate(ctx).into_iter().map(Move::inside).collect()
                };
                let (first, second) = (parts(first), parts(second));
                let mut pairs = vec![];
                for a in &first {
                    for b in &second {
                        if !ctx.budget.spend(1) || !ctx.budget.keep(1) {
                            return pairs;
                        }
                        let (from, to) = (a.effect.from(), a.effect.to());
                        let actions = vec![a.clone(), b.clone()];
                        pairs.push(Move { actions, from, to, ..Move::default() });
                    }
                }
                pairs
            }
            Self::InTurn(rules) => ctx.ahead(|ahead| {
                let mut made = vec![];
                for rule in rules {
                    for m in rule.generate(ahead) {
                        made.push(Arc::unwrap_or_clone(ahead.make(&m, true)));
                    }
                }
                made
            }),
        }
    }
}

/// Joins moves into one. Only the first that does anything stays the player's choice.
fn together(mut moves: Vec<Move>) -> Option<Move> {
    let choice = moves.iter().position(|m| !m.actions.is_empty());
    Move::set_decisions(&mut moves, |index| Some(index) == choice);
    let first = moves.first()?;
    let (from, to) = (first.chosen_from(), first.chosen_to());
    let between = first.between.clone();
    let actions = moves.into_iter().map(Move::inside).collect();
    Some(Move { actions, from, to, between, ..Move::default() })
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Logic> {
    let args = b.args(call);
    Ok(match call.name() {
        "Or" | "And" if args.has("list") => Logic::Each(args.get("list")?),
        "Or" | "And" => Logic::Each(vec![args.get("movesA")?, args.get("movesB")?]),
        "If" => Logic::If(args.get("cond")?, args.get("list")?, args.get("elseList")?),
        "Apply" => Logic::If(args.or("if", Bool::Const(true))?, args.get("effect")?, None),
        "Append" => Logic::Together(args.get("list")?),
        "AllCombinations" => Logic::Pairs(args.get("listA")?, args.get("listB")?),
        "Seq" => Logic::InTurn(args.get("moves")?),
        _ => return Err(b.unsupported(call)),
    })
}
