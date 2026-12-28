//! Sets of sites made from other sets.

use super::Sites;
use crate::language::Call;
use crate::region::Region;
use crate::rules::{Bool, Builder, Context, Int, Numbers, Result, StackEnd};
use crate::site::{OFF, SiteType};

/// A set of sites made from other sets or from numbers.
#[derive(Clone, Debug)]
pub enum Set {
    /// Sites listed one by one. Negative numbers are left out.
    Listed(Numbers),
    /// Sites in any of the sets.
    Union(Vec<Sites>),
    /// Sites in all of the sets.
    Common(Vec<Sites>),
    /// Sites in the first set only.
    Without(Sites, Sites),
    /// All sites of the set but one.
    WithoutSite(Sites, Int),
    /// One set or another. Without a second one, that case is empty.
    If(Bool, Sites, Option<Sites>),
    /// The sites of the set for which a condition holds.
    Where(Sites, Bool),
    /// For every site of the first set, the sites of the second.
    ForSites(Sites, Sites),
    /// For every player, or every one of a list, the sites of the set.
    ForPlayers(Option<Numbers>, Sites),
    /// The levels of a stack for which a condition holds.
    Levels { kind: SiteType, at: Int, from: StackEnd, test: Option<Bool>, start: Option<Int> },
}

impl Set {
    /// Whether a site is in the set, asking about no other sites where possible.
    pub(super) fn lists(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Union(sets) => sets.iter().any(|set| set.lists(site, ctx)),
            Self::Common(sets) => !sets.is_empty() && sets.iter().all(|set| set.lists(site, ctx)),
            Self::Without(all, unwanted) => all.lists(site, ctx) && !unwanted.lists(site, ctx),
            Self::WithoutSite(all, unwanted) => all.lists(site, ctx) && unwanted.eval(ctx) != site,
            Self::If(test, yes, no) => {
                let set = if test.eval(ctx) { Some(yes) } else { no.as_ref() };
                set.is_some_and(|set| set.lists(site, ctx))
            }
            Self::Where(sites, test) => {
                if !sites.lists(site, ctx) {
                    return false;
                }
                let before = std::mem::replace(&mut ctx.vars.site, site);
                let holds = test.eval(ctx);
                ctx.vars.site = before;
                holds
            }
            _ => self.eval(ctx).contains(site),
        }
    }

    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        match self {
            Self::Listed(numbers) => {
                numbers.eval(ctx).into_iter().filter(|&site| site >= 0).collect()
            }
            Self::Union(sets) => {
                let mut all = Region::new();
                sets.iter().for_each(|set| all.add_all(&set.eval(ctx)));
                all
            }
            Self::Common(sets) => {
                let common = sets.iter().map(|set| set.eval(ctx)).reduce(|mut common, set| {
                    common.keep_all(&set);
                    common
                });
                common.unwrap_or_default()
            }
            Self::Without(all, unwanted) => {
                let mut left = all.eval(ctx);
                left.remove_all(&unwanted.eval(ctx));
                left
            }
            Self::WithoutSite(all, unwanted) => {
                let mut left = all.eval(ctx);
                left.remove(unwanted.eval(ctx));
                left
            }
            Self::If(test, yes, no) => {
                let set = if test.eval(ctx) { Some(yes) } else { no.as_ref() };
                set.map_or_else(Region::new, |set| set.eval(ctx))
            }
            Self::Where(sites, test) => {
                let before = ctx.vars.site;
                let mut kept = Region::new();
                let all = sites.eval(ctx);
                ctx.steadily(|ctx| {
                    for site in all.iter() {
                        ctx.vars.site = site;
                        if test.eval(ctx) {
                            kept.insert(site);
                        }
                    }
                });
                ctx.vars.site = before;
                kept
            }
            Self::ForSites(sites, inner) => {
                let before = ctx.vars.site;
                let mut all = Region::new();
                for site in sites.eval(ctx).iter() {
                    ctx.vars.site = site;
                    all.add_all(&inner.eval(ctx));
                }
                ctx.vars.site = before;
                all
            }
            Self::ForPlayers(players, inner) => {
                let before = ctx.vars.player;
                let everyone = 1..=ctx.players();
                let players = match players {
                    // One more than the number of players stands for all of them.
                    Some(players) => {
                        let mut players = players.eval(ctx);
                        players.retain(|&player| (0..=ctx.players() + 1).contains(&player));
                        players
                    }
                    None => everyone.collect(),
                };
                let mut all = Region::new();
                for player in players {
                    ctx.vars.player = player;
                    all.add_all(&inner.eval(ctx));
                }
                ctx.vars.player = before;
                all
            }
            Self::Levels { kind, at, from, test, start } => {
                let site = at.eval(ctx);
                let holder = ctx.play.state.layout().container_of(site);
                let container = ctx.play.state.container(holder);
                let height = container.map_or(0, |held| held.stack_size(*kind, site)) as i32;
                let start = start.as_ref().map_or(OFF, |start| start.eval(ctx));
                let levels = match from {
                    StackEnd::FromBottom => start.max(0)..height,
                    StackEnd::FromTop if (0..height).contains(&start) => 0..start + 1,
                    StackEnd::FromTop => 0..height,
                };
                let before = ctx.vars.level;
                let mut wanted = |level: i32| {
                    ctx.vars.level = level;
                    test.as_ref().is_none_or(|test| test.eval(ctx))
                };
                let kept = match from {
                    StackEnd::FromBottom => levels.filter(|&level| wanted(level)).collect(),
                    StackEnd::FromTop => levels.rev().filter(|&level| wanted(level)).collect(),
                };
                ctx.vars.level = before;
                kept
            }
        }
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Set>> {
    let args = b.args(call);
    let several = || {
        if args.has("regions") {
            args.get("regions")
        } else {
            Ok(vec![args.get("region1")?, args.get("region2")?])
        }
    };
    Ok(Some(match call.path() {
        "functions.region.math.Union" => Set::Union(several()?),
        "functions.region.math.Intersection" => Set::Common(several()?),
        "functions.region.math.Difference" => match args.get("siteToRemove")? {
            Some(site) => Set::WithoutSite(args.get("source")?, site),
            None => Set::Without(args.get("source")?, args.get("subtraction")?),
        },
        "functions.region.math.If" => {
            Set::If(args.get("cond")?, args.get("ok")?, args.get("notOk")?)
        }
        "functions.region.sites.Sites" if args.has("sites") => {
            Set::Listed(Numbers::List(args.get("sites")?))
        }
        "functions.region.sites.Sites" if args.has("array") => Set::Listed(args.get("array")?),
        "functions.region.foreach.ForEach" => match call.word() {
            "Level" => Set::Levels {
                kind: args.kind_to_read("type")?,
                at: args.get("at")?,
                from: args.or("stackDirection", StackEnd::FromTop)?,
                test: args.get("if")?,
                start: args.unprepared("startAt")?,
            },
            "Team" => return Err(b.unsupported(call)),
            _ if args.has("of") => Set::ForSites(args.get("of")?, args.get("region")?),
            _ if args.has("if") => Set::Where(args.get("region")?, args.get("if")?),
            _ if args.has("players") => Set::ForPlayers(args.get("players")?, args.get("region")?),
            _ => Set::ForPlayers(None, args.get("region")?),
        },
        _ => return Ok(None),
    }))
}
