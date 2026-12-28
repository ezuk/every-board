//! Rules for how a game ends.

use std::sync::Arc;

use super::{Bool, Build, Builder, Context, Float, Int, Result, ResultType, Role};
use crate::language::Arg;
use crate::play::{Place, Verdict};

/// The end rules of a game or of one phase. All of them are tried after every move.
#[derive(Clone, Debug)]
pub struct End(Vec<EndRule>);

#[derive(Clone, Debug)]
enum EndRule {
    /// Gives a result if a condition holds. The first of the cases that applies replaces it.
    If { test: Bool, cases: Vec<EndRule>, result: Option<Award> },
    /// Gives a result to each player for whom a condition holds.
    ForEachPlayer { except_mover: bool, test: Bool, result: Award },
    /// Gives a result for each track for which a condition holds.
    ForEachTrack { test: Bool, result: Award },
}

/// A result that a rule gives.
#[derive(Clone, Debug)]
enum Award {
    Verdict(Role, Verdict),
    ByScore { scores: Vec<(Role, Int)>, lowest_first: Bool },
    Payoffs(Vec<(Role, Float)>),
}

impl End {
    /// Applies every rule. With `pass_ends`, the game is drawn once everyone passes.
    pub fn judge(&self, ctx: &mut Context<'_>, pass_ends: bool) {
        ctx.play.standing.begin_verdicts();
        for rule in &self.0 {
            if let Some((role, verdict)) = rule.due(ctx) {
                give(role, verdict, ctx);
            }
        }
        if pass_ends && ctx.play.standing.outcome.is_none() && ctx.play.all_passed() {
            ctx.play.standing.decide_all(Verdict::Draw);
        }
    }

    /// The pieces of the line, chain, ring or pattern that a rule asks for and that is there now.
    pub(crate) fn deciding(&self, ctx: &mut Context<'_>) -> Vec<Place> {
        let tests = self.0.iter().filter_map(|rule| match rule {
            EndRule::If { test, result: Some(_), .. } => Some(test),
            _ => None,
        });
        let mut found = tests.map(|test| test.deciding(ctx));
        found.find(|sites| !sites.is_empty()).unwrap_or_default()
    }
}

impl End {
    /// Applies every rule to a match. The standing is that of the match, while the position is that
    /// of the round which has just ended.
    pub(crate) fn judge_match(&self, ctx: &mut Context<'_>) {
        ctx.play.standing.begin_verdicts();
        for rule in &self.0 {
            match rule.due(ctx) {
                Some((role, verdict)) if role.is_team() => give(role, verdict, ctx),
                Some((role, Verdict::Win)) => self.win_match(role.number(ctx), ctx),
                Some((_, verdict)) => ctx.play.standing.stop_match(verdict),
                None => {}
            }
        }
    }

    /// Lets a player win a match, together with everyone else whom a rule makes a winner now.
    fn win_match(&self, player: i32, ctx: &mut Context<'_>) {
        let place = ctx.play.standing.free_place();
        ctx.play.standing.win_place(player, place);
        for rule in &self.0 {
            if let Some((role, Verdict::Win)) = rule.due(ctx) {
                let other = role.number(ctx);
                ctx.play.standing.win_place(other, place);
            }
        }
        ctx.play.standing.close_match(place);
    }
}

impl EndRule {
    /// The result to give now, if any. Java only looks at whether the player is still in the game,
    /// but a result for everyone counts even once the game is over.
    fn due(&self, ctx: &mut Context<'_>) -> Option<(Role, Verdict)> {
        let (role, verdict) = self.eval(ctx)??;
        let who = role.number(ctx);
        let counts = ctx.play.standing.is_active(who) || who == ctx.players() + 1;
        counts.then_some((role, verdict))
    }

    /// Nothing if the rule does not apply. Otherwise the result that is due, unless the rule has
    /// already given it or has none.
    fn eval(&self, ctx: &mut Context<'_>) -> Option<Option<(Role, Verdict)>> {
        match self {
            Self::If { test, .. } if !test.eval(ctx) => None,
            Self::If { cases, result, .. } => {
                if let Some(due) = cases.iter().find_map(|case| case.eval(ctx)) {
                    return Some(due);
                }
                Some(match result {
                    Some(Award::Verdict(role, verdict)) => Some((*role, *verdict)),
                    // Java never counts scores that only apply when none of the cases does.
                    Some(award) if cases.is_empty() => {
                        award.give(ctx);
                        None
                    }
                    _ => None,
                })
            }
            Self::ForEachPlayer { except_mover, test, result } => {
                let outer = ctx.vars.player;
                for player in 1..=ctx.players() {
                    let skip = *except_mover && player == ctx.mover();
                    if skip || !ctx.play.standing.is_active(player) {
                        continue;
                    }
                    ctx.vars.player = player;
                    if test.eval(ctx) {
                        result.give(ctx);
                    }
                }
                ctx.vars.player = outer;
                Some(None)
            }
            Self::ForEachTrack { test, result } => {
                let outer = ctx.vars.track;
                for track in 0..ctx.game.equipment.board.tracks.len() {
                    if !ctx.play.standing.any_active() || !ctx.budget.spend(1) {
                        break;
                    }
                    ctx.vars.track = track as i32;
                    if test.eval(ctx) {
                        result.give(ctx);
                    }
                }
                ctx.vars.track = outer;
                Some(None)
            }
        }
    }
}

impl Award {
    fn give(&self, ctx: &mut Context<'_>) {
        match self {
            Self::Verdict(role, verdict) => give(*role, *verdict, ctx),
            Self::ByScore { scores, lowest_first } => {
                let lowest_first = lowest_first.eval(ctx);
                for (role, score) in scores {
                    let (player, score) = (role.number(ctx), score.eval(ctx));
                    let known = usize::try_from(player).ok();
                    let slot = known.and_then(|player| {
                        Arc::make_mut(&mut ctx.play.standing.scores).get_mut(player)
                    });
                    if let Some(slot) = slot {
                        *slot = score;
                    }
                }
                ctx.play.standing.rank_by_score(lowest_first);
            }
            Self::Payoffs(payoffs) => {
                for (role, payoff) in payoffs {
                    let (player, payoff) = (role.number(ctx), payoff.eval(ctx));
                    ctx.play.standing.pay(player, payoff.into());
                }
                ctx.play.standing.rank_by_payoff();
            }
        }
    }
}

/// Gives a result to a player, a team or everyone.
fn give(role: Role, verdict: Verdict, ctx: &mut Context<'_>) {
    let who = role.number(ctx);
    let turn = &mut ctx.play.state.turn;
    let (standing, players) = (&mut ctx.play.standing, &ctx.play.state.players);
    match (role, verdict) {
        // Java does nothing when a team loses or draws.
        (role, Verdict::Loss | Verdict::Draw) if role.is_team() => {}
        (role, Verdict::Win) if role.is_team() => {
            let team = |player: i32| players.team(player as usize).map(|team| team as i32);
            standing.win_as_team(who, team);
        }
        (Role::All, verdict) => standing.decide_all(verdict),
        (_, verdict) => {
            let mut next = turn.next as i32;
            standing.decide(who, verdict, &mut next);
            turn.next = next as usize;
        }
    }
}

impl Build for End {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let Arg::Call(call) = arg else { return Err(b.unexpected(arg, "end rules")) };
        let args = b.args(call);
        let one = args.get::<Option<EndRule>>("endRule")?;
        one.map_or_else(|| args.get("endRules"), |rule| Ok(vec![rule])).map(Self)
    }
}

impl Build for EndRule {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let Arg::Call(call) = arg else { return Err(b.unexpected(arg, "an end rule")) };
        let args = b.args(call);
        match call.path() {
            "rules.end.If" => {
                // Java numbers votes and proposals in this order.
                let test = args.get("test")?;
                let one = args.get::<Option<Self>>("sub")?;
                let cases = one.map_or_else(|| args.get("subs"), |case| Ok(vec![case]))?;
                Ok(Self::If { test, cases, result: args.get("result")? })
            }
            "rules.end.ForEach" if !args.has("trackType") => Ok(Self::ForEachPlayer {
                except_mover: args.get::<Option<Role>>("type")? == Some(Role::NonMover),
                test: args.get("if")?,
                result: args.get("result")?,
            }),
            "rules.end.ForEach" => {
                // The word only says which form this is.
                args.pass_over(&["trackType"]);
                let args = b.args(call);
                Ok(Self::ForEachTrack { test: args.get("if")?, result: args.get("result")? })
            }
            _ => Err(b.unsupported(call)),
        }
    }
}

impl Build for Award {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let Arg::Call(call) = arg else { return Err(b.unexpected(arg, "a result")) };
        let args = b.args(call);
        match call.path() {
            "rules.end.Result" => Ok(Self::Verdict(args.get("who")?, verdict(args.get("result")?))),
            "rules.end.ByScore" => Ok(Self::ByScore {
                scores: args.get("finalScore")?,
                lowest_first: args.or("misere", Bool::Const(false))?,
            }),
            "rules.end.Payoffs" => Ok(Self::Payoffs(args.get("finalPayoffs")?)),
            _ => Err(b.unsupported(call)),
        }
    }
}

/// A player and a score.
impl Build for (Role, Int) {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let Arg::Call(call) = arg else { return Err(b.unexpected(arg, "a player and a score")) };
        let args = b.args(call);
        Ok((args.get("role")?, args.get("score")?))
    }
}

/// A player and a payoff.
impl Build for (Role, Float) {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let Arg::Call(call) = arg else { return Err(b.unexpected(arg, "a player and a payoff")) };
        let args = b.args(call);
        Ok((args.get("role")?, args.get("payoff")?))
    }
}

fn verdict(result: ResultType) -> Verdict {
    match result {
        ResultType::Win => Verdict::Win,
        ResultType::Loss => Verdict::Loss,
        ResultType::Draw => Verdict::Draw,
        ResultType::Tie => Verdict::Tie,
        ResultType::Abandon | ResultType::Crash => Verdict::Abandon,
    }
}
