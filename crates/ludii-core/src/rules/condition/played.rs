//! Conditions about the game in progress.

use std::sync::Arc;

use super::Bool;
use crate::direction::Direction;
use crate::language::Call;
use crate::region::Region;
use crate::rules::census::{self, Census};
use crate::rules::groups::{each_group, exists};
use crate::rules::{
    Builder, Context, Directions, Int, Moves, Numbers, Repetition, Result, Role, Sites,
};
use crate::site::{OFF, SiteType};
use crate::state::Secret;

/// A condition about the game in progress.
#[derive(Clone, Debug)]
pub enum Played {
    Empty(SiteType, Int),
    Occupied(SiteType, Int),
    /// Whether every one of some sites is in a set.
    In(Vec<Int>, Sites),
    /// Whether every one of some numbers is in a list.
    Listed(Vec<Int>, Numbers),
    Player(Relation, Int),
    /// Whether something has happened to a player.
    Triggered(Arc<str>, Int),
    /// Whether the last move went to a site of this kind.
    LastTo(SiteType),
    Even(Int),
    Odd(Int),
    Visited(Int),
    /// Whether a die shows this number.
    AnyDie(Int),
    Pending,
    Full,
    Cycle,
    Repeat(Repetition),
    /// Whether the vote for a proposal was successful.
    Decided(i32),
    /// Whether something has been proposed.
    Proposed(i32),
    Hidden {
        secret: Secret,
        kind: SiteType,
        at: Int,
        level: Int,
        player: Int,
    },
    /// Whether the last move was a pass.
    WasPass,
    AllPassed,
    DiceUsed,
    DiceEqual,
    /// Whether a condition holds for every site of a set.
    AllSites(Sites, Bool),
    /// Whether a condition holds for every site of a set and no two of them hold the same piece.
    AllDifferent(Sites, Bool),
    /// Whether a condition holds for every group.
    AllGroups {
        kind: SiteType,
        directions: Directions,
        of: Option<Bool>,
        test: Bool,
    },
    NoPieces(Census),
    /// Whether a player had no moves when it was their turn.
    NoMoves(Role),
    CanMove(Moves),
}

/// What a player is to the player whose turn it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Mover,
    Next,
    Prev,
    Active,
    Enemy,
    Friend,
}

impl Relation {
    fn holds(self, player: i32, ctx: &Context<'_>) -> bool {
        let turn = &ctx.play.state.turn;
        let is = |number: usize| player == number as i32;
        let players = &ctx.play.state.players;
        let team =
            |player: i32| usize::try_from(player).ok().and_then(|player| players.team(player));
        let teams = ctx.play.state.layout().features().flags.team;
        let ally = || team(player) == team(ctx.mover());
        match self {
            Self::Mover => is(turn.mover),
            Self::Next => is(turn.next),
            Self::Prev => is(turn.prev),
            Self::Active => player > 0 && ctx.play.standing.is_active(player),
            Self::Enemy if player == 0 => false,
            Self::Enemy if teams => !ally(),
            Self::Enemy => !is(turn.mover),
            Self::Friend if teams => ally(),
            Self::Friend => is(turn.mover),
        }
    }
}

impl Played {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Empty(kind, site) => {
                let site = site.eval(ctx);
                // Java picks the container by the number of the site, whatever its kind.
                let state = &ctx.play.state;
                let holder = state.layout().container_of(site);
                let on_board = holder > 0 || ctx.board().element(*kind, site).is_some();
                let held = state.container(holder).filter(|_| on_board);
                site >= 0 && held.is_some_and(|held| held.is_empty(*kind, site))
            }
            Self::Occupied(kind, site) => {
                let site = site.eval(ctx);
                let state = &ctx.play.state;
                let held = state.container(state.layout().container_of(site));
                site >= 0 && held.is_some_and(|held| held.what(*kind, site) != 0)
            }
            Self::In(sites, region) => match &sites[..] {
                [site] => {
                    let site = site.eval(ctx);
                    site >= 0 && region.contains(site, ctx)
                }
                sites => sites.iter().all(|site| {
                    let site = site.eval(ctx);
                    site >= 0 && region.eval(ctx).contains(site)
                }),
            },
            Self::Listed(items, numbers) => items.iter().all(|item| {
                let item = item.eval(ctx);
                numbers.eval(ctx).contains(&item)
            }),
            Self::Player(relation, player) => relation.holds(player.eval(ctx), ctx),
            Self::Triggered(_, player) => {
                let player = player.eval(ctx);
                ctx.play.standing.is_active(player)
                    && ctx.play.state.players.is_triggered(player as usize)
            }
            Self::LastTo(kind) => {
                let places = ctx.play.moves.last().and_then(|m| m.chosen_places());
                places.map_or(*kind == SiteType::Cell, |(_, to)| to.kind == *kind)
            }
            Self::Even(value) => value.eval(ctx) & 1 == 0,
            Self::Odd(value) => value.eval(ctx) & 1 == 1,
            Self::Visited(site) => {
                let site = site.eval(ctx);
                ctx.play.state.memory.is_visited(site)
            }
            Self::AnyDie(value) => {
                let value = value.eval(ctx);
                ctx.play.state.dice.current.first().is_some_and(|dice| dice.contains(&value))
            }
            Self::Pending => !ctx.play.state.pending.values().is_empty(),
            Self::Full => {
                let board = ctx.play.state.container(0);
                board.is_none_or(|board| board.empty_sites(ctx.game.default_site).next().is_none())
            }
            Self::Cycle => {
                let length = (ctx.players() * ctx.players()) as usize;
                let recent = |back: usize| {
                    let index = ctx.play.positions.len().checked_sub(back + 1)?;
                    ctx.play.positions.get(index)
                };
                ctx.play.positions.len() >= 3 * length
                    && (0..2 * length).all(|back| recent(back) == recent(back + length))
            }
            Self::Repeat(kind) => {
                let play = &ctx.play;
                match kind {
                    Repetition::Positional => {
                        let key = play.positional_key();
                        play.positions.iter().any(|&earlier| earlier == key)
                    }
                    Repetition::Situational => {
                        let key = play.situational_key();
                        play.positions.iter().any(|&earlier| earlier == key)
                    }
                    Repetition::PositionalInTurn => {
                        play.turn_positions.contains(&play.positional_key())
                    }
                    Repetition::SituationalInTurn => {
                        play.turn_positions.contains(&play.situational_key())
                    }
                }
            }
            Self::Decided(number) => ctx.play.state.memory.decided == *number,
            Self::Proposed(number) => ctx.play.state.memory.propositions.contains(number),
            Self::Hidden { secret, kind, at, level, player } => {
                let site = at.eval(ctx);
                if site < 0 {
                    return false;
                }
                let (level, player) = (level.eval(ctx), player.eval(ctx));
                let state = &ctx.play.state;
                let held = state.container(state.layout().container_of(site));
                match (held, usize::try_from(level), usize::try_from(player)) {
                    (Some(held), Ok(level), Ok(player)) => {
                        held.is_hidden(*kind, site, level, player, *secret)
                    }
                    _ => false,
                }
            }
            Self::WasPass => ctx.play.moves.last().is_some_and(|m| m.is_pass()),
            // Java says no before there have been as many moves as players.
            Self::AllPassed => {
                ctx.play.move_number() >= ctx.players() as usize && ctx.play.all_passed()
            }
            Self::DiceUsed => ctx.play.state.dice.current.iter().flatten().all(|&face| face == 0),
            Self::DiceEqual => ctx.play.state.dice.all_equal,
            Self::AllSites(sites, test) => {
                let before = ctx.vars.site;
                let holds = sites.eval(ctx).iter().all(|site| {
                    ctx.vars.site = site;
                    test.eval(ctx)
                });
                ctx.vars.site = before;
                holds
            }
            Self::AllDifferent(sites, test) => {
                let before = ctx.vars.site;
                let kind = ctx.game.default_site;
                let mut seen = Region::new();
                let holds = sites.eval(ctx).iter().all(|site| {
                    ctx.vars.site = site;
                    if !test.eval(ctx) {
                        return false;
                    }
                    // Java looks for the piece on the board only.
                    let on_board = exists(ctx, kind, site);
                    let what = if on_board { ctx.play.state.what(kind, site) } else { 0 };
                    let new = !seen.contains(what);
                    seen.insert(what);
                    new
                });
                ctx.vars.site = before;
                holds
            }
            Self::AllGroups { kind, directions, of, test } => {
                each_group(ctx, *kind, directions, of.as_ref(), |ctx| test.eval(ctx))
            }
            Self::NoPieces(census) => census.is_empty(ctx),
            Self::NoMoves(role) => no_moves(*role, ctx),
            Self::CanMove(moves) => can_move(moves, ctx),
        }
    }
}

impl Played {
    /// Whether Java does not work the condition out now, and just calls it false.
    pub(super) fn fails_anyway(&self, ctx: &Context<'_>) -> bool {
        matches!(self, Self::NoMoves(_)) && ctx.vars.looking_for_moves
    }
}

/// Whether a player had no moves. For the next player, this looks ahead.
fn no_moves(role: Role, ctx: &mut Context<'_>) -> bool {
    if role == Role::Next {
        if ctx.vars.looking_for_moves {
            return false;
        }
        let (mover, next) = (ctx.mover(), Role::Next.number(ctx));
        let game = ctx.game;
        ctx.vars.looking_for_moves = true;
        if ctx.play.standing.outcome.is_none() && ctx.play.standing.any_active() {
            let after = ctx.play.standing.next_active(next);
            ctx.as_player(next, mover, after, |ctx| game.look_for_stalemate(ctx));
        } else {
            game.look_for_stalemate(ctx);
        }
        ctx.vars.looking_for_moves = false;
    }
    let player = role.number(ctx);
    usize::try_from(player).is_ok_and(|player| ctx.play.state.players.is_stalemated(player))
}

/// Whether a rule has any move. The ends of the last move count as visited, and afterwards never do.
fn can_move(moves: &Moves, ctx: &mut Context<'_>) -> bool {
    if !ctx.play.state.layout().features().flags.visited {
        return moves.can_move(ctx);
    }
    let ends = ctx.play.moves.last().map_or([OFF, OFF], |m| [m.from, m.to]);
    ends.iter().for_each(|&site| ctx.play.state.memory.set_visited(site, true));
    let can = ctx.changed_for_a_while(|ctx| moves.can_move(ctx));
    ends.iter().for_each(|&site| ctx.play.state.memory.set_visited(site, false));
    ctx.forget_what_is_known();
    can
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Played>> {
    let args = b.args(call);
    let player = || args.one_of(&["index", "role"]);
    let path = call.path();
    let group = path.strip_prefix("functions.booleans.").and_then(|path| path.split_once('.'));
    Ok(Some(match (group.map_or("", |(group, _)| group), call.word()) {
        ("is", "Empty") => Played::Empty(args.kind("type")?, args.get("at")?),
        ("is", "Occupied") => Played::Occupied(args.kind_to_read("type")?, args.get("at")?),
        ("is", "In") => {
            let sites = if args.has("sites") {
                args.get("sites")?
            } else {
                vec![args.or("site", Int::to())?]
            };
            match args.get("array")? {
                Some(numbers) => Played::Listed(sites, numbers),
                None => Played::In(sites, args.get("region")?),
            }
        }
        ("is", "Mover") => Played::Player(Relation::Mover, player()?),
        ("is", "Next") => Played::Player(Relation::Next, player()?),
        ("is", "Prev") => Played::Player(Relation::Prev, player()?),
        ("is", "Active") => Played::Player(Relation::Active, player()?),
        ("is", "Enemy") => Played::Player(Relation::Enemy, player()?),
        ("is", "Friend") => Played::Player(Relation::Friend, player()?),
        ("is", "Triggered") => Played::Triggered(args.get("event")?, player()?),
        ("is", "LastTo") => Played::LastTo(args.get("type")?),
        ("is", "Even") => Played::Even(args.get("value")?),
        ("is", "Odd") => Played::Odd(args.get("value")?),
        ("is", "Visited") => Played::Visited(args.get("value")?),
        ("is", "AnyDie") => Played::AnyDie(args.get("value")?),
        ("is", "Pending") => Played::Pending,
        ("is", "Full") => Played::Full,
        ("is", "Cycle") => Played::Cycle,
        ("is", "Repeat") => Played::Repeat(args.or("repetitionType", Repetition::Positional)?),
        ("is", "Decided") => Played::Decided(b.proposal(&args.get("string")?)),
        ("is", "Proposed") => Played::Proposed(b.proposal(&args.get("string")?)),
        ("is", "Hidden") => Played::Hidden {
            secret: args.or("dataType", Secret::All)?,
            kind: args.kind("type")?,
            at: args.get("at")?,
            level: args.or("level", Int::Const(0))?,
            player: args.get("to")?,
        },
        ("was", "Pass") => Played::WasPass,
        ("all", "Passed") => Played::AllPassed,
        ("all", "DiceUsed") => Played::DiceUsed,
        ("all", "DiceEqual") => Played::DiceEqual,
        ("all", "Sites") => Played::AllSites(args.get("region")?, args.get("if")?),
        ("all", "Different") if args.has("if") => {
            Played::AllDifferent(args.get("region")?, args.get("if")?)
        }
        ("all", "Groups") => Played::AllGroups {
            kind: args.kind("type")?,
            directions: args.or("directions", Directions::only(Direction::Adjacent))?,
            of: args.get("of")?,
            test: args.get("if")?,
        },
        ("no", "Pieces") => Played::NoPieces(census::build(call, b)?),
        ("no", "Moves") => Played::NoMoves(args.get("playerFn")?),
        ("can", "Move") => Played::CanMove(args.get("moves")?),
        _ => return Ok(None),
    }))
}
