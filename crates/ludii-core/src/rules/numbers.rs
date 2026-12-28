//! Rules that give a list of whole numbers. Lists keep their order and repeats.

use std::sync::Arc;

use super::groups::GroupSizes;
use super::kept::Kept;
use super::{Bool, Build, Builder, Context, Directions, Int, Result, Role, Sites};
use crate::board::Relation;
use crate::direction::{Direction, Facing};
use crate::language::{Arg, Call};

/// A rule that gives a list of whole numbers.
#[derive(Clone, Debug)]
pub enum Numbers {
    /// Numbers written one by one.
    List(Vec<Int>),
    /// The numbers of some sites, from low to high.
    Sites(Box<Sites>),
    /// The players of the team that an enclosing rule goes through.
    Team,
    /// The first list, with one occurrence taken out for every number of the second.
    Without(Box<(Numbers, Numbers)>),
    /// The list, with one occurrence of a number taken out.
    WithoutOne(Box<(Numbers, Int)>),
    /// The first list, and then what is new in each of the others.
    Union(Vec<Numbers>),
    /// The numbers of the first list that are in all others too.
    Common(Vec<Numbers>),
    /// One list or another. Without a second one, that case is empty.
    If(Box<(Bool, Numbers, Option<Numbers>)>),
    /// A number worked out for every pair of sites.
    Results(Box<(Ends, Ends, Int)>),
    /// Values that were remembered, under a name or without one.
    Remembered(Option<Arc<str>>),
    /// Players with a role, seen from the mover or from another player.
    Players(Box<(Role, Option<Int>, Bool)>),
    /// The turns that make a piece face these directions.
    Rotations(Vec<Direction>),
    /// The size of each group of some pieces.
    GroupSizes(Box<GroupSizes>),
    /// What they were when the game was compiled.
    Kept(Box<Kept<Numbers, Vec<i32>>>),
}

/// One site or several.
#[derive(Clone, Debug)]
pub enum Ends {
    /// One site, unless it is negative.
    One(Int),
    /// Several sites.
    Many(Sites),
}

impl Ends {
    /// The sites, from low to high.
    pub fn eval(&self, ctx: &mut Context<'_>) -> Vec<i32> {
        match self {
            Self::One(site) => Some(site.eval(ctx)).filter(|&site| site >= 0).into_iter().collect(),
            Self::Many(sites) => sites.eval(ctx).iter().collect(),
        }
    }
}

impl Numbers {
    /// Works out the numbers.
    pub fn eval(&self, ctx: &mut Context<'_>) -> Vec<i32> {
        match self {
            Self::List(items) => items.iter().map(|item| item.eval(ctx)).collect(),
            Self::Sites(sites) => sites.eval(ctx).iter().collect(),
            Self::Team => ctx.vars.team.as_deref().unwrap_or_default().to_vec(),
            Self::Without(lists) => {
                let mut left = lists.0.eval(ctx);
                for number in lists.1.eval(ctx) {
                    take_out(&mut left, number);
                }
                left
            }
            Self::WithoutOne(parts) => {
                let mut left = parts.0.eval(ctx);
                take_out(&mut left, parts.1.eval(ctx));
                left
            }
            Self::Union(lists) => {
                let mut lists = lists.iter();
                let mut all = lists.next().map_or(vec![], |list| list.eval(ctx));
                for list in lists {
                    for number in list.eval(ctx) {
                        if !all.contains(&number) {
                            all.push(number);
                        }
                    }
                }
                all
            }
            Self::Common(lists) => {
                let mut lists = lists.iter().map(|list| list.eval(ctx)).collect::<Vec<_>>();
                let mut common = if lists.is_empty() { vec![] } else { lists.remove(0) };
                common.retain(|number| lists.iter().all(|list| list.contains(number)));
                common
            }
            Self::If(parts) => {
                let (test, yes, no) = &**parts;
                let list = if test.eval(ctx) { Some(yes) } else { no.as_ref() };
                list.map_or(vec![], |list| list.eval(ctx))
            }
            Self::Results(parts) => {
                let (from, to, number) = &**parts;
                let before = (ctx.vars.from, ctx.vars.to);
                let mut results = vec![];
                for from in from.eval(ctx) {
                    ctx.vars.from = from;
                    for to in to.eval(ctx) {
                        ctx.vars.to = to;
                        results.push(number.eval(ctx));
                    }
                }
                (ctx.vars.from, ctx.vars.to) = before;
                results
            }
            Self::Remembered(None) => ctx.play.state.memory.values().to_vec(),
            Self::Remembered(Some(name)) => ctx.play.state.memory.named(name).to_vec(),
            Self::Players(parts) => {
                let (role, of, test) = &**parts;
                players(*role, of.as_ref(), test, ctx)
            }
            Self::Rotations(directions) => rotations(directions, ctx),
            Self::Kept(kept) => kept.eval(ctx, Self::eval),
            Self::GroupSizes(groups) => groups.eval(ctx),
        }
    }
}

/// The numbers of the turns that face the given directions, each once. A direction such as
/// `Orthogonal` stands for all those of the board.
fn rotations(directions: &[Direction], ctx: &mut Context<'_>) -> Vec<i32> {
    let (board, kind) = (ctx.board(), ctx.game.default_site);
    let all = board.directions(kind, Relation::All).len() as i32;
    // Turns are counted in steps of the directions of the board for each side of a cell. Java
    // takes -1 for the sides of a board that is not one regular tiling.
    let sides = ctx.game.equipment.board.sides_per_cell().map_or(-1, |sides| sides as i32);
    let ratio = all.checked_div(sides).unwrap_or(0);
    if ratio == 0 {
        ctx.budget.fail("Pieces cannot be turned on a board with so few directions");
        return vec![];
    }
    let mut turns = vec![];
    for &direction in directions {
        let facings = match Facing::new(direction) {
            Some(facing) => vec![facing],
            None => Relation::of(direction)
                .map_or(vec![], |relation| board.directions(kind, relation).to_vec()),
        };
        for facing in facings {
            let turn = facing.index() as i32 / ratio;
            if !turns.contains(&turn) {
                turns.push(turn);
            }
        }
    }
    turns
}

/// Takes out the first occurrence of a number.
fn take_out(list: &mut Vec<i32>, number: i32) {
    if let Some(index) = list.iter().position(|&other| other == number) {
        list.remove(index);
    }
}

/// The players with a role for whom a condition holds.
fn players(role: Role, of: Option<&Int>, test: &Bool, ctx: &mut Context<'_>) -> Vec<i32> {
    let (count, mover) = (ctx.players(), ctx.mover());
    let teams = ctx.play.state.layout().features().flags.team;
    let of = match of.map(|of| of.eval(ctx)) {
        // Only a real player has friends and enemies.
        Some(of) if of == 0 || of > count => return vec![],
        Some(of) => of,
        None => mover,
    };
    let candidates = match role {
        Role::All => 0..=count + 1,
        Role::NonMover => 0..=count,
        Role::Friend if !teams => return vec![of],
        Role::Team(team) if !teams => {
            return Some(team).filter(|&t| t <= count).into_iter().collect();
        }
        _ => 1..=count,
    };
    let team_of = |player: i32, ctx: &Context<'_>| {
        let player = usize::try_from(player).ok()?;
        ctx.play.state.players.team(player)
    };
    let before = ctx.vars.player;
    let mut found = vec![];
    for player in candidates {
        ctx.vars.player = player;
        let team = team_of(player, ctx);
        let related = match role {
            Role::All => true,
            Role::NonMover => player != mover,
            Role::Enemy if teams => player != mover && team != team_of(of, ctx),
            Role::Enemy => player != of,
            Role::Ally => teams && player != of && team == team_of(of, ctx),
            Role::Friend => team == team_of(of, ctx),
            Role::Team(number) => team.is_some_and(|team| team as i32 == number),
            _ => false,
        };
        if test.eval(ctx) && related {
            found.push(player);
        }
    }
    ctx.vars.player = before;
    found
}

impl Build for Numbers {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Call(call) => Ok(match Kept::new(build(call, b)?, call, b) {
                Ok(kept) => Self::Kept(kept.into()),
                Err(numbers) => numbers,
            }),
            Arg::List(_) => Vec::build(arg, b).map(Self::List),
            arg => Err(b.unexpected(arg, "a list of numbers")),
        }
    }
}

fn build(call: &Call, b: &Builder<'_>) -> Result<Numbers> {
    let args = b.args(call);
    let several = || {
        if args.has("arrays") {
            args.get("arrays")
        } else {
            Ok(vec![args.get("array1")?, args.get("array2")?])
        }
    };
    let ends = |name: &str| match call.arg(name) {
        Arg::Call(end) if end.package().starts_with("game.functions.region") => {
            args.get(name).map(Ends::Many)
        }
        _ => args.get(name).map(Ends::One),
    };
    Ok(match (call.path(), call.word()) {
        ("functions.intArray.array.Array", _) if args.has("region") => {
            Numbers::Sites(args.get("region")?)
        }
        ("functions.intArray.array.Array", _) => Numbers::List(args.get("ints")?),
        ("functions.intArray.iteraror.Team", _) => Numbers::Team,
        ("functions.intArray.math.Difference", _) => match args.get("intToRemove")? {
            Some(number) => Numbers::WithoutOne(Box::new((args.get("source")?, number))),
            None => Numbers::Without(Box::new((args.get("source")?, args.get("subtraction")?))),
        },
        ("functions.intArray.math.Union", _) => Numbers::Union(several()?),
        // Java takes order and repeats from the second list when there are just two.
        ("functions.intArray.math.Intersection", _) if args.has("array1") => {
            Numbers::Common(vec![args.get("array2")?, args.get("array1")?])
        }
        ("functions.intArray.math.Intersection", _) => Numbers::Common(several()?),
        ("functions.intArray.math.If", _) => {
            Numbers::If(Box::new((args.get("cond")?, args.get("ok")?, args.get("notOk")?)))
        }
        ("functions.intArray.math.Results", _) => {
            Numbers::Results(Box::new((ends("from")?, ends("to")?, args.get("function")?)))
        }
        ("functions.intArray.values.Values", "Remembered") => {
            Numbers::Remembered(args.get("name")?)
        }
        ("functions.intArray.players.Players", word) => {
            let role = Role::from_name(word).ok_or_else(|| b.unsupported(call))?;
            let of = if call.has_parameter("of") { args.get("of")? } else { None };
            Numbers::Players(Box::new((role, of, args.or("if", Bool::Const(true))?)))
        }
        ("functions.intArray.state.Rotations", _) => {
            Numbers::Rotations(args.list("directionOfRotation", "directionsOfRotation")?)
        }
        ("functions.intArray.sizes.Sizes", "Group") => Numbers::GroupSizes(Box::new(GroupSizes {
            kind: args.kind("type")?,
            directions: args.or("directions", Directions::only(Direction::Adjacent))?,
            of: args.any(&["of", "role"])?,
            test: args.get("if")?,
            min: args.get("min")?,
            visible: args.get("isVisible")?,
        })),
        _ => return Err(b.unsupported(call)),
    })
}
