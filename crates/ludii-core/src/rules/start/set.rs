//! Giving sites and players properties before the game begins.

use std::sync::Arc;

use super::Needs;
use super::place::{known_sites, one_site};
use crate::language::Call;
use crate::play::{Effect, Place};
use crate::rules::{Bool, Builder, Context, Ends, Int, Numbers, Result, Role, Sites, Who};
use crate::site::{OFF, SiteType};
use crate::state::Secret;

/// `(set ...)`: a property that something has from the start.
#[derive(Clone, Debug)]
pub(super) enum Setting {
    /// A piece on each of some sites. Which one depends on a player. Java counts a list of
    /// coordinates as one piece.
    Pieces { role: Role, kind: SiteType, sites: Numbers, is_one: bool },
    /// How many pieces of the last component are on each site.
    Count(Int, SiteType, Sites),
    /// What it costs to be on each site.
    Cost(Int, SiteType, Sites),
    /// The phase of each site.
    Phase(Int, SiteType, Sites),
    /// The score of every player.
    Scores(Int),
    /// The score of one player.
    Score(Role, Int),
    /// What one player owns, or every player.
    Amount(Option<Role>, Int),
    /// The members of a team.
    Team(Int, Vec<Role>),
    /// Values to remember, under a name or without one.
    Remember { name: Option<Arc<str>>, values: Ends, unique: Option<Bool> },
    /// Something about sites that some players cannot see.
    Hide(Hide),
}

/// Hides something about some sites.
#[derive(Clone, Debug)]
pub(super) struct Hide {
    secrets: Vec<Secret>,
    kind: SiteType,
    sites: Sites,
    level: Int,
    hidden: Bool,
    from: Role,
}

impl Setting {
    pub(super) fn apply(&self, ctx: &mut Context<'_>) {
        let players = 1..=ctx.players();
        match self {
            Self::Pieces { role, kind, sites, .. } => {
                let Some(what) = piece_of(*role, ctx) else { return };
                for site in sites.eval(ctx) {
                    ctx.set_up(Effect::Add {
                        at: Place::new(*kind, site),
                        what,
                        count: 1,
                        state: OFF,
                        rotation: OFF,
                        value: OFF,
                        stack: false,
                    });
                }
            }
            Self::Count(count, kind, sites) => {
                let what = ctx.game.equipment.components.len() as i32 - 1;
                if what < 1 {
                    return;
                }
                for site in sites.eval(ctx).iter() {
                    let count = count.eval(ctx);
                    ctx.set_up(Effect::SetCount { at: Place::new(*kind, site), what, count });
                }
            }
            Self::Cost(cost, kind, sites) => {
                for site in sites.eval(ctx).iter() {
                    let cost = cost.eval(ctx);
                    ctx.set_up(Effect::SetCost { at: Place::new(*kind, site), cost });
                }
            }
            Self::Phase(phase, kind, sites) => {
                for site in sites.eval(ctx).iter() {
                    let phase = phase.eval(ctx);
                    ctx.set_up(Effect::SetPhase { at: Place::new(*kind, site), phase });
                }
            }
            Self::Scores(score) => {
                let score = score.eval(ctx);
                players.for_each(|player| {
                    ctx.set_up(Effect::SetScore { player, score, add: false });
                });
            }
            Self::Score(role, score) => {
                let (player, score) = (role.number(ctx), score.eval(ctx));
                ctx.set_up(Effect::SetScore { player, score, add: false });
            }
            Self::Amount(role, amount) => {
                let amount = amount.eval(ctx);
                let players = match role {
                    Some(role) => vec![role.number(ctx)],
                    None => players.collect(),
                };
                for player in players {
                    ctx.set_up(Effect::SetAmount { player, amount });
                }
            }
            Self::Team(team, roles) => {
                let team = team.eval(ctx);
                for role in roles {
                    let player = role.number(ctx);
                    if players.contains(&player) {
                        ctx.set_up(Effect::JoinTeam { team, player });
                    }
                }
            }
            Self::Remember { name, values, unique } => {
                let values = values.eval(ctx);
                let unique = unique.as_ref().is_some_and(|unique| unique.eval(ctx));
                for value in values {
                    let memory = &ctx.play.state.memory;
                    let known = match name {
                        Some(name) => memory.named(name),
                        None => memory.values(),
                    };
                    if !unique || !known.contains(&value) {
                        ctx.set_up(Effect::Remember { name: name.clone(), value });
                    }
                }
            }
            Self::Hide(hide) => hide.apply(ctx),
        }
    }

    pub(super) fn needs(&self, needs: &mut Needs, ctx: &mut Context<'_>) {
        match self {
            Self::Pieces { is_one: true, .. } => needs.pieces(1, 1),
            Self::Pieces { sites, .. } => needs.pieces(1, sites.eval(ctx).len()),
            Self::Count(count, _, sites) => {
                let sites = sites.eval(ctx).len();
                needs.pieces(count.eval(ctx), sites);
            }
            _ => {}
        }
    }

    pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(call);
        let sites = |one: &str, several: &str| -> Result<Sites> {
            if args.has(several) { args.get(several) } else { Ok(Sites::one(args.get(one)?)) }
        };
        let forgotten_sites = || match args.has("to") {
            true => args.unprepared("to"),
            false => Ok(Sites::one(args.unprepared("at")?)),
        };
        let pieces = |sites, is_one| -> Result<Self> {
            Ok(Self::Pieces { role: args.get("role")?, kind: args.kind("type")?, sites, is_one })
        };
        Ok(match call.word() {
            "RememberValue" => Self::Remember {
                name: args.get("name")?,
                values: if args.has("regionValue") {
                    Ends::Many(args.get("regionValue")?)
                } else {
                    Ends::One(args.get("value")?)
                },
                unique: args.get("unique")?,
            },
            "Hidden" => {
                let secrets: Vec<Secret> = args.list("dataType", "dataTypes")?;
                Self::Hide(Hide {
                    secrets: if secrets.is_empty() { vec![Secret::All] } else { secrets },
                    kind: args.kind("type")?,
                    sites: sites("at", "region")?,
                    level: args.or("level", Int::Const(0))?,
                    hidden: args.or("value", Bool::Const(true))?,
                    from: args.get("to")?,
                })
            }
            "Count" => Self::Count(args.get("value")?, args.kind("type")?, sites("at", "to")?),
            "Cost" => Self::Cost(args.get("value")?, args.kind("type")?, forgotten_sites()?),
            "Phase" => Self::Phase(args.get("value")?, args.kind("type")?, forgotten_sites()?),
            "Score" => match args.get("role")? {
                Some(Role::Each | Role::All) => Self::Scores(args.get("value")?),
                Some(role) => Self::Score(role, args.get("value")?),
                None => return Err(b.invalid(call, "This does not say whose score to set")),
            },
            "Amount" => Self::Amount(args.get("role")?, args.get("value")?),
            "Team" => Self::Team(args.get("index")?, args.get("roles")?),
            _ if call.has_parameter("role") && call.has_parameter("coords") => {
                let sites = if args.has("coords") {
                    Numbers::List(known_sites(args, b)?)
                } else if args.has("region") {
                    Numbers::Sites(Box::new(args.get("region")?))
                } else {
                    Numbers::List(args.get("locs")?)
                };
                pieces(sites, args.has("coords"))?
            }
            _ if call.has_parameter("role") => {
                let site = one_site(args, call, b)?;
                pieces(Numbers::List(site.into_iter().collect()), true)?
            }
            _ => return Err(b.unsupported(call)),
        })
    }
}

/// The component that stands for a player in `(set P1 ...)`. Java uses the player's number as the
/// number of the component.
fn piece_of(role: Role, ctx: &Context<'_>) -> Option<i32> {
    let equipment = &ctx.game.equipment;
    let owned = |owner: i32| equipment.components_where(|piece| piece.owner == owner);
    let what = match role {
        Role::Neutral => owned(0).first().copied()?,
        Role::Shared | Role::All => {
            let everyone = ctx.players() + 1;
            owned(everyone).first().copied().unwrap_or(everyone)
        }
        role => role.number(ctx),
    };
    (1..equipment.components.len() as i32).contains(&what).then_some(what)
}

impl Hide {
    fn apply(&self, ctx: &mut Context<'_>) {
        let sites = self.sites.eval(ctx);
        let level = self.level.eval(ctx);
        let hidden = self.hidden.eval(ctx);
        let players = if self.from.is_many() {
            Who::Role(self.from).players(ctx)
        } else {
            Some(self.from.number(ctx))
                .filter(|p| (1..=ctx.players()).contains(p))
                .into_iter()
                .collect()
        };
        for &secret in &self.secrets {
            for site in sites.iter() {
                for &player in &players {
                    let at = Place::at_level(self.kind, site, level);
                    ctx.set_up(Effect::Hide { secret, at, player, hidden });
                }
            }
        }
    }
}
