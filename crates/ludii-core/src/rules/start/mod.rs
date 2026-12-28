//! Rules for setting up a game.

mod early;
mod place;
mod set;

use std::sync::Arc;

use place::{Placement, Scatter, Shuffle, Stack};
use set::Setting;

use super::{Bool, Build, Builder, Context, Int, Numbers, Result, Sites};
use crate::budget::Stop;
use crate::game::Flags;
use crate::language::{Arg, Call};
use crate::play::{Effect, Move, Place};
use crate::site::{OFF, SiteType};

/// The rules for setting up a game, in order.
#[derive(Clone, Debug, Default)]
pub struct Start(Vec<StartRule>);

/// One rule for the setup.
#[derive(Clone, Debug)]
enum StartRule {
    /// Puts pieces down.
    Place(Box<Placement>),
    /// Puts pieces on top of each other.
    Stack(Box<Stack>),
    /// Puts pieces on sites picked by chance.
    Scatter(Box<Scatter>),
    /// Puts pieces on one site in an order picked by chance.
    Shuffle(Box<Shuffle>),
    /// Gives dominoes to the players.
    Deal(i32),
    /// Gives a site or a player some property.
    Set(Box<Setting>),
    /// Fills in values of a puzzle that are known from the start.
    Solve(SiteType, Vec<(i32, i32)>),
    /// Repeats a rule.
    Each(Box<(Each, StartRule)>),
}

/// What a rule is repeated for.
#[derive(Clone, Debug)]
enum Each {
    /// Every site of a set for which a condition holds.
    Site(Sites, Bool),
    /// Every number from the first to the last.
    Value(Int, Int),
    /// Every player, or every one of a list.
    Player(Option<Numbers>),
    /// Every team that has members.
    Team,
}

/// What the setup needs from the storage of positions.
#[derive(Clone, Copy, Debug, Default)]
pub struct Needs {
    /// How many pieces can come together.
    pub count: i32,
    /// The highest local state.
    pub state: i32,
    /// What sites have to keep.
    pub flags: Flags,
}

impl Needs {
    /// Makes room for this many pieces on each of `sites` sites.
    fn pieces(&mut self, count: i32, sites: usize) {
        self.count = self.count.saturating_add(count.saturating_mul(sites as i32));
    }

    /// Lets sites keep a count if this many pieces come to one of them.
    fn several(&mut self, count: i32) {
        if count > 1 {
            self.flags |= Flags::COUNT;
        }
    }

    fn state(&mut self, state: i32) {
        self.state = self.state.max(state);
    }
}

impl Start {
    /// Sets the game up. Every piece put down is recorded as a move of nobody.
    pub fn apply(&self, ctx: &mut Context<'_>) {
        self.0.iter().for_each(|rule| rule.apply(ctx));
    }

    /// The sites that a puzzle starts with a value for. Java only looks at the first rule.
    pub(crate) fn given(&self) -> impl Iterator<Item = i32> + '_ {
        let pairs = match self.0.first() {
            Some(StartRule::Solve(_, pairs)) => pairs.as_slice(),
            _ => &[],
        };
        pairs.iter().map(|&(site, _)| site)
    }

    /// What the rules need from the storage of positions.
    pub fn needs(&self, ctx: &mut Context<'_>) -> Needs {
        let mut needs = Needs::default();
        self.0.iter().for_each(|rule| rule.needs(&mut needs, ctx));
        needs
    }
}

impl StartRule {
    fn apply(&self, ctx: &mut Context<'_>) {
        match self {
            Self::Place(placement) => placement.apply(ctx),
            Self::Stack(stack) => stack.apply(ctx),
            Self::Scatter(scatter) => scatter.apply(ctx),
            Self::Shuffle(shuffle) => shuffle.apply(ctx),
            Self::Deal(count) => place::deal(*count, ctx),
            Self::Set(setting) => setting.apply(ctx),
            Self::Solve(kind, pairs) => {
                for &(site, value) in pairs {
                    ctx.set_up(Effect::Solve { at: Place::new(*kind, site), value });
                }
            }
            Self::Each(each) => each.0.apply(&each.1, ctx),
        }
    }

    fn needs(&self, needs: &mut Needs, ctx: &mut Context<'_>) {
        match self {
            Self::Place(placement) => placement.needs(needs, ctx),
            Self::Stack(stack) => stack.needs(needs, ctx),
            Self::Scatter(scatter) => scatter.needs(needs, ctx),
            Self::Set(setting) => setting.needs(needs, ctx),
            Self::Shuffle(shuffle) => shuffle.needs(needs, ctx),
            // Java does not look into a loop over numbers, and only for the flags into the others.
            Self::Each(each) if !matches!(each.0, Each::Value(..)) => {
                let mut inner = Needs::default();
                each.1.needs(&mut inner, ctx);
                needs.flags |= inner.flags;
            }
            Self::Deal(_) | Self::Solve(..) | Self::Each(_) => {}
        }
    }
}

impl Each {
    fn apply(&self, rule: &StartRule, ctx: &mut Context<'_>) {
        let before = ctx.vars.clone();
        match self {
            Self::Site(sites, test) => {
                for site in sites.eval(ctx).iter() {
                    ctx.vars.site = site;
                    if test.eval(ctx) {
                        rule.apply(ctx);
                    }
                }
            }
            Self::Value(first, last) => {
                for value in first.eval(ctx)..=last.eval(ctx) {
                    ctx.vars.value = value;
                    if !ctx.budget.spend(1) {
                        break;
                    }
                    rule.apply(ctx);
                }
            }
            Self::Player(players) => {
                let known = 0..=ctx.players() + 1;
                let players = match players {
                    Some(players) => players.eval(ctx),
                    None => (1..=ctx.players()).collect(),
                };
                for player in players.into_iter().filter(|player| known.contains(player)) {
                    ctx.vars.player = player;
                    rule.apply(ctx);
                }
            }
            Self::Team => {
                for team in 1..=ctx.players() {
                    let members = ctx.team_members(team);
                    if !members.is_empty() {
                        ctx.vars.team = Some(members.into());
                        rule.apply(ctx);
                    }
                }
            }
        }
        ctx.vars = before;
    }
}

impl Context<'_> {
    /// Makes a change as part of the setup.
    pub(crate) fn set_up(&mut self, mut effect: Effect) {
        self.check_place(&effect);
        if self.budget.spend(1) && self.budget.keep(1) {
            self.play.state.settle(&mut effect);
            self.play.change(&effect, &self.game.dice);
            self.play.moves.push(Arc::new(Move::new(effect.follows())));
            self.play.setup_moves += 1;
        }
    }

    /// Stops if a change is about a site past the last one. Java crashes then.
    fn check_place(&self, effect: &Effect) {
        let Some((_, Place { kind, site, .. })) = effect.places() else { return };
        let of_kind = self.board().elements(kind).len();
        let last = of_kind.max(self.game.equipment.container_of.len());
        if usize::try_from(site).is_ok_and(|site| site >= last) {
            self.budget.stop(Stop::NoSuchSite(site));
        }
    }

    /// The players of a team.
    fn team_members(&self, team: i32) -> Vec<i32> {
        let players = &self.play.state.players;
        let inside = |&player: &i32| players.team(player as usize) == usize::try_from(team).ok();
        (1..=self.players()).filter(inside).collect()
    }
}

impl Build for Start {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let call = arg.call().ok_or_else(|| b.unexpected(arg, "rules for the setup"))?;
        let rules = b.args(call).list("rule", "rules")?;
        let mut calls = call.peek("rule").calls().chain(call.peek("rules").calls());
        calls.try_for_each(|rule| early::check(rule, b))?;
        Ok(Self(rules))
    }
}

impl Build for StartRule {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let call = arg.call().ok_or_else(|| b.unexpected(arg, "a rule for the setup"))?;
        let args = b.args(call);
        Ok(match (call.path(), call.word()) {
            ("rules.start.place.Place", "Stack") => Self::Stack(Stack::build(call, b)?.into()),
            ("rules.start.place.Place", "Random") if args.has("where") => {
                Self::Shuffle(Shuffle::build(call, b)?.into())
            }
            ("rules.start.place.Place", "Random") => Self::Scatter(Scatter::build(call, b)?.into()),
            ("rules.start.place.Place", _) => Self::Place(Placement::build(call, b)?.into()),
            ("rules.start.Deal", _) if deals_dominoes(call) => Self::Deal(args.or("count", 1)?),
            ("rules.start.deductionPuzzle.Set", _) => {
                let pairs: Vec<Vec<i32>> = args.get("pairs")?;
                let pair = |pair: Vec<i32>| match pair[..] {
                    [site, value, ..] => Ok((site, value)),
                    _ => Err(b.invalid(call, "Expected pairs of a site and a value")),
                };
                Self::Solve(args.kind("type")?, pairs.into_iter().map(pair).collect::<Result<_>>()?)
            }
            ("rules.start.forEach.ForEach", word) => {
                let each = match word {
                    "Site" => Each::Site(args.get("regionFn")?, args.or("if", Bool::Const(true))?),
                    "Value" => Each::Value(args.get("min")?, args.get("max")?),
                    "Team" => Each::Team,
                    "Player" => Each::Player(None),
                    _ => Each::Player(Some(args.get("players")?)),
                };
                Self::Each(Box::new((each, args.get("startingRule")?)))
            }
            ("rules.start.set.Set", _) => Self::Set(Setting::build(call, b)?.into()),
            _ => return Err(b.unsupported(call)),
        })
    }
}

/// Whether `(deal ...)` is about dominoes. No game deals cards.
fn deals_dominoes(call: &Call) -> bool {
    matches!(call.arg("type"), Arg::Word(word) if word.name == "Dominoes")
}

/// A number that is [`OFF`] when the author leaves it out.
fn optional(call: &Call, name: &str, b: &Builder<'_>) -> Result<Int> {
    if call.has_parameter(name) {
        b.args(call).or(name, Int::Const(OFF))
    } else {
        Ok(Int::Const(OFF))
    }
}
