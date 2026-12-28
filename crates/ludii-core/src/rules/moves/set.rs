//! Moves that change numbers: scores, states, values, counters and what players remember.

use std::sync::Arc;

use super::parts::{At, To, or_usual};
use crate::language::Call;
use crate::play::{Action, Effect, Move, Place};
use crate::rules::{Bool, Builder, Context, Ends, Int, Numbers, Result, Who};
use crate::site::{OFF, SiteType};
use crate::state::Secret;

/// A rule that changes a number or a note, not where pieces are.
#[derive(Clone, Debug)]
pub(super) enum Setting {
    /// The mover moves again.
    MoveAgain,
    NextPlayer(Numbers),
    /// Sets the scores of players, or adds to them.
    Score {
        players: Vec<Who>,
        scores: Vec<Int>,
        add: bool,
    },
    PlayerValue(Int, Int),
    /// Sets a value by name, or the temporary one.
    Var(Option<Arc<str>>, Int),
    Counter(Int),
    Pot(Int),
    /// Marks the next turn as waiting for something.
    Pending(Option<Ends>),
    State(Spot, Int),
    Value(Spot, Int),
    Count(Spot, Int),
    Rotation(Rotation),
    Hide(Hide),
    Remember {
        name: Option<Arc<str>>,
        value: Int,
        unique: Option<Bool>,
    },
    StorePosition,
    Forget {
        name: Option<Arc<str>>,
        value: Int,
    },
    ForgetAll(Option<Arc<str>>),
    /// Records that something has happened to a player.
    Trigger(Arc<str>, Int),
}

/// A site and maybe a level.
#[derive(Clone, Debug)]
pub(super) struct Spot {
    kind: SiteType,
    at: Int,
    level: Option<Int>,
}

/// Turns a piece.
#[derive(Clone, Debug)]
pub(super) struct Rotation {
    kind: SiteType,
    at: Int,
    directions: Vec<Int>,
    previous: Bool,
    next: Bool,
}

/// Hides something about some sites, or shows it again.
#[derive(Clone, Debug)]
pub(super) struct Hide {
    secrets: Vec<Secret>,
    kind: SiteType,
    at: At,
    level: Int,
    hidden: Bool,
    from: Who,
}

/// A move without a place.
fn placeless(effect: Effect, chosen: bool) -> Move {
    let action = Action { effect, decision: chosen };
    Move { from: OFF, to: OFF, ..Move::new(action) }
}

impl Spot {
    /// Changes the state of the piece here, if the numbers and the site make sense.
    fn set_state(&self, state: &Int, ctx: &mut Context<'_>) -> Option<Effect> {
        let state = state.eval(ctx);
        let level = self.level(ctx);
        if state < 0 || level < OFF {
            return None;
        }
        let site = self.at.eval(ctx);
        let play = &ctx.play.state;
        let in_hand = play.layout().container_of(site) > 0;
        let kind = play.layout().kind_at(self.kind, site);
        let on_board = usize::try_from(site).is_ok_and(|site| site < play.board_sites(kind));
        let at = Place { kind, site, level };
        (in_hand || on_board).then_some(Effect::SetState { at, state })
    }

    /// Changes the value of the piece here, if the numbers make sense. Unlike for a state, Java
    /// takes any site, evaluates the level before the value, and keeps the kind of site in a hand.
    fn set_value(&self, value: &Int, ctx: &mut Context<'_>) -> Option<Effect> {
        let level = self.level(ctx);
        let value = value.eval(ctx);
        if value < 0 || level < OFF {
            return None;
        }
        let at = Place { kind: self.kind, site: self.at.eval(ctx), level };
        Some(Effect::SetValue { at, value })
    }

    fn level(&self, ctx: &mut Context<'_>) -> i32 {
        self.level.as_ref().map_or(OFF, |level| level.eval(ctx))
    }
}

impl Setting {
    /// Whether Java forgets what should follow from the rule.
    pub(super) fn drops_then(&self) -> bool {
        matches!(
            self,
            Self::NextPlayer(_)
                | Self::Counter(_)
                | Self::Pot(_)
                | Self::Pending(_)
                | Self::Trigger(..)
        )
    }

    pub(super) fn generate(&self, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        let mover = ctx.mover();
        let players = ctx.players();
        let real = |player: &i32| (1..=players).contains(player);
        let effect = match self {
            Self::MoveAgain => Effect::SetNextPlayer(mover),
            Self::NextPlayer(numbers) => {
                let next = numbers.eval(ctx).into_iter().filter(real);
                let set =
                    |player| Move { mover, ..placeless(Effect::SetNextPlayer(player), chosen) };
                return next.map(set).collect();
            }
            Self::Score { players, scores, add } => {
                let mut moves = vec![];
                for (who, score) in players.iter().zip(scores) {
                    let several = matches!(who, Who::Role(_));
                    let set = |player, score| Effect::SetScore { player, score, add: *add };
                    if several {
                        let score = score.eval(ctx);
                        let players = who.players(ctx).into_iter();
                        moves.extend(players.map(|player| Move::new(set(player, score).follows())));
                    } else {
                        let player = who.number(ctx);
                        moves.push(Move::new(set(player, score.eval(ctx)).follows()));
                    }
                }
                return moves;
            }
            Self::PlayerValue(player, value) => {
                let player = player.eval(ctx);
                if !(0..=players).contains(&player) {
                    return vec![];
                }
                let value = value.eval(ctx);
                let set = Effect::SetPlayerValue { player, value };
                return vec![Move { mover, ..placeless(set, false) }];
            }
            Self::Var(None, value) => Effect::SetTemp(value.eval(ctx)),
            Self::Var(Some(name), value) => {
                Effect::SetVar { name: name.clone(), value: value.eval(ctx) }
            }
            Self::Counter(value) => Effect::SetCounter(value.eval(ctx)),
            Self::Pot(value) => Effect::SetPot(value.eval(ctx)),
            Self::Pending(None) => Effect::SetPending(OFF),
            Self::Pending(Some(Ends::One(value))) => Effect::SetPending(value.eval(ctx)),
            Self::Pending(Some(sites)) => {
                let set = |site| Effect::SetPending(site).follows();
                let actions: Vec<Action> = sites.eval(ctx).into_iter().map(set).collect();
                if actions.is_empty() {
                    return vec![];
                }
                let first = Move::new(actions[0].clone());
                return vec![Move { actions, ..first }];
            }
            Self::State(spot, state) => match spot.set_state(state, ctx) {
                Some(effect) => effect,
                None => return vec![],
            },
            Self::Value(spot, value) => match spot.set_value(value, ctx) {
                Some(effect) => effect,
                None => return vec![],
            },
            Self::Count(spot, count) => {
                let site = spot.at.eval(ctx);
                let count = count.eval(ctx);
                let state = &ctx.play.state;
                let what = state.what(state.layout().kind_at(spot.kind, site), site);
                Effect::SetCount { at: Place::new(spot.kind, site), what, count }
            }
            Self::Rotation(rotation) => return rotation.generate(chosen, ctx),
            Self::Hide(hide) => return vec![hide.generate(ctx)],
            Self::Remember { name, value, unique } => {
                let value = value.eval(ctx);
                let unique = unique.as_ref().is_some_and(|unique| unique.eval(ctx));
                let memory = &ctx.play.state.memory;
                let known = match name {
                    Some(name) => memory.named(name),
                    None => memory.values(),
                };
                if unique && known.contains(&value) {
                    return vec![];
                }
                Effect::Remember { name: name.clone(), value }
            }
            Self::StorePosition => Effect::StorePosition,
            Self::Forget { name, value } => {
                Effect::Forget { name: name.clone(), value: value.eval(ctx) }
            }
            Self::ForgetAll(name) => return forget_all(name.as_ref(), ctx),
            Self::Trigger(event, player) => {
                Effect::Trigger { event: event.clone(), player: player.eval(ctx) }
            }
        };
        vec![Move::new(effect.follows())]
    }
}

/// One move that takes every value off a list, or off all lists.
fn forget_all(name: Option<&Arc<str>>, ctx: &Context<'_>) -> Vec<Move> {
    let memory = &ctx.play.state.memory;
    let mut actions = vec![];
    let mut forget = |name: Option<Arc<str>>, values: &[i32]| {
        let one = |&value| Effect::Forget { name: name.clone(), value }.follows();
        actions.extend(values.iter().map(one));
    };
    match name {
        Some(name) => forget(Some(name.clone()), memory.named(name)),
        None => {
            forget(None, memory.values());
            for name in memory.names() {
                forget(Some(name.into()), memory.named(name));
            }
        }
    }
    match actions.first() {
        Some(first) => {
            vec![Move { ..Move { actions: actions.clone(), ..Move::new(first.clone()) } }]
        }
        None => vec![],
    }
}

impl Rotation {
    fn generate(&self, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        let site = self.at.eval(ctx);
        if site == OFF {
            return vec![];
        }
        let mut rotations: Vec<i32> = self.directions.iter().map(|turn| turn.eval(ctx)).collect();
        let state = &ctx.play.state;
        let now = state.rotation(state.layout().kind_at(self.kind, site), site);
        let last = ctx.play.state.layout().features().max_rotations as i32 - 1;
        if self.previous.eval(ctx) {
            rotations.push(if now > 0 { now - 1 } else { last });
        }
        if self.next.eval(ctx) {
            rotations.push(if now < last { now + 1 } else { 0 });
        }
        let at = Place::new(self.kind, site);
        let mover = ctx.mover();
        let turn = |rotation| Effect::SetRotation { at, rotation };
        let one = |rotation| Move::new(Action { effect: turn(rotation), decision: chosen });
        rotations.into_iter().map(|rotation| Move { mover, ..one(rotation) }).collect()
    }
}

impl Hide {
    fn generate(&self, ctx: &mut Context<'_>) -> Move {
        let sites = self.at.sites(ctx);
        let (level, hidden) = (self.level.eval(ctx), self.hidden.eval(ctx));
        let players = match &self.from {
            Who::Role(role) if role.is_many() => role.players(ctx),
            who => {
                let player = who.number(ctx);
                Some(player).filter(|p| (1..=ctx.players()).contains(p)).into_iter().collect()
            }
        };
        let mut actions = vec![];
        for &secret in &self.secrets {
            for &site in &sites {
                let at = Place { kind: self.kind, site, level };
                let hide = |&player| Effect::Hide { secret, at, player, hidden }.follows();
                actions.extend(players.iter().map(hide));
            }
        }
        Move { actions, ..Move::default() }
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Setting>> {
    let args = b.args(call);
    let nothing = || Int::Const(OFF);
    let spot = || -> Result<Spot> {
        let level = args.get("level")?;
        Ok(Spot { kind: args.kind("type")?, at: args.get("at")?, level })
    };
    let numbers = |one: &str, several: &str| match args.get(one)? {
        Some(number) => Ok(Numbers::List(vec![number])),
        None => args.get(several),
    };
    Ok(Some(match (call.name(), call.word()) {
        ("MoveAgain", _) => Setting::MoveAgain,
        ("Set", "NextPlayer") => Setting::NextPlayer(numbers("who", "nextPlayers")?),
        ("Move", "Set") if call.words().any(|word| word == "NextPlayer") => {
            Setting::NextPlayer(numbers("who", "nextPlayers")?)
        }
        ("Set", "Score") => Setting::Score {
            players: vec![args.one_of(&["role", "player"])?],
            scores: vec![args.get("value")?],
            add: false,
        },
        ("AddScore", _) if args.has("score") => Setting::Score {
            players: vec![args.one_of(&["role", "player"])?],
            scores: vec![args.get("score")?],
            add: true,
        },
        ("AddScore", _) => Setting::Score {
            players: if args.has("roles") { args.get("roles")? } else { args.get("players")? },
            scores: args.get("scores")?,
            add: true,
        },
        ("Set", "Value") if call.has_parameter("player") => {
            Setting::PlayerValue(args.one_of(&["player", "role"])?, args.get("value")?)
        }
        ("Set", "Var") => Setting::Var(args.get("name")?, args.or("newValue", nothing())?),
        ("Set", "Counter") => Setting::Counter(args.or("newValue", nothing())?),
        ("Set", "Pot") => Setting::Pot(args.or("newValue", nothing())?),
        ("Set", "Pending") => Setting::Pending(match args.get("region")? {
            Some(sites) => Some(Ends::Many(sites)),
            None => args.get::<Option<Int>>("value")?.map(Ends::One),
        }),
        ("Set", "State") => Setting::State(spot()?, args.get("value")?),
        ("Set", "Value") => Setting::Value(spot()?, args.get("value")?),
        ("Set", "Count") => Setting::Count(spot()?, args.get("value")?),
        ("Set", "Rotation") => Setting::Rotation(rotation(call, b)?),
        ("Move", "Set") if call.words().any(|word| word == "Rotation") => {
            Setting::Rotation(rotation(call, b)?)
        }
        ("Set", "Hidden") => {
            let mut secrets = args.list("dataType", "dataTypes")?;
            if secrets.is_empty() {
                secrets.push(Secret::All);
            }
            Setting::Hide(Hide {
                secrets,
                kind: args.kind("type")?,
                at: match args.get("region")? {
                    Some(sites) => At::Sites(sites),
                    None => At::Site(args.get("at")?),
                },
                level: args.or("level", Int::Const(0))?,
                hidden: args.or("value", Bool::Const(true))?,
                from: args.get("to")?,
            })
        }
        ("Remember", "Value") => Setting::Remember {
            name: args.get("name")?,
            value: args.get("value")?,
            unique: args.get("unique")?,
        },
        ("Remember", "State") => Setting::StorePosition,
        ("Forget", _) if call.has_parameter("valueType") => {
            args.pass_over(&["valueType"]);
            Setting::ForgetAll(args.get("name")?)
        }
        ("Forget", _) => Setting::Forget { name: args.get("name")?, value: args.get("value")? },
        ("Trigger", _) => {
            Setting::Trigger(args.get("event")?, args.one_of(&["indexPlayer", "role"])?)
        }
        _ => return Ok(None),
    }))
}

fn rotation(call: &Call, b: &Builder<'_>) -> Result<Rotation> {
    let args = b.args(call);
    let To { kind, at, .. } =
        or_usual(call, "to", b, |b| To { at: At::Site(Int::from()), ..To::usual(b) })?;
    Ok(Rotation {
        kind,
        // Java turns the piece that a move starts from when the rule names a set of sites.
        at: if let At::Site(site) = at { site } else { Int::from() },
        directions: args.list("direction", "directions")?,
        previous: args.or("previous", Bool::Const(true))?,
        next: args.or("next", Bool::Const(true))?,
    })
}
