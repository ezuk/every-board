//! Moves that are about the players: picking sites, voting, betting, changing seats, rolling dice
//! and passing notes.

use std::sync::Arc;

use super::parts::{At, From, To, holds};
use crate::board::Area;
use crate::language::Call;
use crate::play::{Action, Effect, Move, Place, Shift};
use crate::rules::{
    Bool, Builder, Context, Directions, Float, Int, Mode, Numbers, Range, Result, Role, Sites,
    View, Who,
};
use crate::site::{OFF, SiteType};

/// A rule that leaves the pieces alone, or only makes two of them change places.
#[derive(Clone, Debug)]
pub(super) enum Choice {
    /// Picks a site, or one site after another.
    Select(Box<Select>),
    /// Suggests something for the players to vote on.
    Propose(Vec<Proposal>),
    Vote(Vec<Proposal>),
    /// Bets any amount within the limits.
    Bet {
        player: Int,
        amounts: Range,
    },
    /// Two players change seats.
    SwapPlayers(Int, Int),
    /// The pieces on two sites change places.
    SwapPieces(Int, Int),
    /// Rolls all dice.
    Roll,
    /// Shows players a message.
    Note {
        from: Option<Int>,
        to: Who,
        message: Message,
    },
}

/// Where to pick from, where to pick next, and who picks.
#[derive(Clone, Debug)]
pub(super) struct Select {
    from: From,
    to: Option<To>,
    mover: Option<Role>,
}

/// A text that players can vote on, and its number.
type Proposal = (Arc<str>, i32);

/// What a note says.
#[derive(Clone, Debug)]
pub(super) enum Message {
    Text(Arc<str>),
    Int(Int),
    Float(Float),
    Bool(Bool),
    Range(Range),
    Numbers(Numbers),
    Sites(Sites),
    Directions(Directions),
}

impl Message {
    /// The words, as Java writes them.
    fn words(&self, ctx: &mut Context<'_>) -> Arc<str> {
        match self {
            Self::Text(text) => return text.clone(),
            Self::Int(number) => number.eval(ctx).to_string(),
            Self::Float(number) => decimal(number.eval(ctx)),
            Self::Bool(test) => test.eval(ctx).to_string(),
            Self::Range(range) => {
                let (min, max) = range.eval(ctx);
                format!("[{min};{max}]")
            }
            // Java gives an address in memory, which would tell nobody anything.
            Self::Numbers(numbers) => format!("[{}]", listed(numbers.eval(ctx))),
            Self::Sites(sites) => format!("{{{}}}", listed(sites.eval(ctx).iter())),
            Self::Directions(directions) => {
                let kind = ctx.game.default_site;
                let middle = ctx.board().area(kind, Area::Centre).first().copied().unwrap_or(OFF);
                let directions = directions.eval(View::from(kind, middle), ctx);
                format!("[{}]", listed(directions.iter().map(|direction| direction.name())))
            }
        }
        .into()
    }
}

fn listed(items: impl IntoIterator<Item = impl ToString>) -> String {
    items.into_iter().map(|item| item.to_string()).collect::<Vec<_>>().join(", ")
}

/// A number as Java writes it.
fn decimal(value: f32) -> String {
    let size = value.abs();
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    if value == 0.0 || value.is_nan() || (1e-3..1e7).contains(&size) {
        return format!("{value:?}");
    }
    let text = format!("{value:E}");
    if text.contains('.') { text } else { text.replace('E', ".0E") }
}

impl Choice {
    pub(super) fn generate(&self, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        let mover = ctx.mover();
        let nowhere = |actions| Move { actions, from: OFF, to: OFF, mover, ..Move::default() };
        let one = |effect| nowhere(vec![Action { effect, decision: chosen }]);
        match self {
            Self::Select(parts) => {
                let Select { from, to, mover } = &**parts;
                let mut moves = select(from, to.as_ref(), chosen, ctx);
                let mover = mover.map_or(ctx.mover(), |role| role.number(ctx));
                moves.iter_mut().for_each(|m| m.mover = mover);
                moves
            }
            Self::Propose(texts) => {
                let propose = |(text, number)| Effect::Propose { text, number };
                texts.iter().cloned().map(propose).map(one).collect()
            }
            Self::Vote(texts) => {
                let vote = |(text, number)| Effect::Vote { text, number };
                texts.iter().cloned().map(vote).map(one).collect()
            }
            Self::Bet { player, amounts } => {
                let player = player.eval(ctx);
                let (min, max) = amounts.eval(ctx);
                let together = ctx.game.mode == Mode::Simultaneous;
                let mover = if together { player } else { mover };
                let within = (min..=max).take_while(|_| ctx.budget.keep(1));
                let bet = |amount| Effect::Bet { player, amount }.chosen();
                within.map(|amount| Move { mover, ..nowhere(vec![bet(amount)]) }).collect()
            }
            Self::SwapPlayers(first, second) => {
                let (first, second) = (first.eval(ctx), second.eval(ctx));
                let swap = Effect::SwapPlayers { first, second }.chosen();
                let next = Effect::SetNextPlayer(mover).follows();
                vec![nowhere(vec![swap, next])]
            }
            Self::SwapPieces(first, second) => {
                let (first, second) = (first.eval(ctx), second.eval(ctx));
                let what = ctx.play.state.what(SiteType::Cell, second);
                let [here, there] = [first, second].map(|site| Place::new(SiteType::Cell, site));
                // Java names the cells for the shift, and leaves the kind open for the other piece.
                let put = Effect::Add {
                    at: Place::new(ctx.game.default_site, first),
                    what,
                    count: 1,
                    state: OFF,
                    rotation: OFF,
                    value: OFF,
                    stack: false,
                };
                // Only the shift counts as the player's choice.
                let shift = Effect::Shift(Shift::new(here, there));
                let actions = [(shift, chosen), (put, false)]
                    .map(|(effect, decision)| Action { effect, decision });
                vec![Move { from: first, to: second, ..nowhere(actions.into()) }]
            }
            Self::Roll => {
                let actions = roll(ctx).into_iter().map(Effect::follows).collect();
                // Java does not say whose move it is.
                vec![Move { actions, ..Move::default() }]
            }
            Self::Note { from, to, message } => {
                let mut text = message.words(ctx);
                if let Some(from) = from {
                    text = format!("P{} {text}", from.eval(ctx)).into();
                }
                let players = match to {
                    Who::Role(Role::All) => (1..=ctx.players()).collect(),
                    to => vec![to.number(ctx)],
                };
                let known =
                    players.into_iter().filter(|player| (1..=ctx.players()).contains(player));
                let note = |player| Effect::Note { message: text.clone(), player };
                known.map(|player| Move::new(note(player).follows())).collect()
            }
        }
    }
}

/// Every pick of one site, or of two if there is somewhere to go.
fn select(from: &From, to: Option<&To>, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
    let before = (ctx.vars.from, ctx.vars.to);
    let mut moves = vec![];
    let mut add = |from: Place, to: Option<Place>| {
        let action = Action { effect: Effect::Select { from, to }, decision: chosen };
        let to = to.unwrap_or(from).site;
        moves.push(Move { from: from.site, to, ..Move::new(action) });
    };
    for site in all_sites(&from.at, ctx) {
        if site == OFF || !ctx.budget.spend(1) || !ctx.has_site(from.kind, site) {
            continue;
        }
        let level = match &from.level {
            _ if !ctx.play.state.layout().is_stacking() => OFF,
            Some(level) => level.eval(ctx),
            None => ctx.play.state.stack_size(from.kind, site) as i32 - 1,
        };
        (ctx.vars.from, ctx.vars.to) = (site, site);
        if !holds(from.test.as_ref(), ctx) {
            continue;
        }
        let start = Place { kind: from.kind, site, level };
        let Some(to) = to else {
            add(start, None);
            continue;
        };
        for site in all_sites(&to.at, ctx) {
            if site < 0 || !ctx.budget.spend(1) || !ctx.has_site(to.kind, site) {
                continue;
            }
            let level = match &to.level {
                Some(level) => level.eval(ctx),
                None => ctx.play.state.stack_size(to.kind, site) as i32 - 1,
            };
            ctx.vars.to = site;
            if holds(to.test.as_ref(), ctx) {
                add(start, Some(Place { kind: to.kind, site, level }));
            }
        }
    }
    (ctx.vars.from, ctx.vars.to) = before;
    moves
}

fn all_sites(at: &At, ctx: &mut Context<'_>) -> Vec<i32> {
    match at {
        At::Site(site) => vec![site.eval(ctx)],
        At::Sites(sites) => sites.eval(ctx).iter().collect(),
    }
}

/// Throws all dice. The last change says whether they all came to rest on the same side.
fn roll(ctx: &mut Context<'_>) -> Vec<Effect> {
    let game = ctx.game;
    let mut effects = vec![];
    let mut first = None;
    let mut equal = true;
    let hands = (0..game.dice.containers.len()).filter_map(|hand| ctx.dice_sites(hand));
    for site in hands.flatten().collect::<Vec<_>>() {
        let what = ctx.play.state.what(SiteType::Cell, site) as usize;
        let sides = game.dice.faces.get(what).map_or(0, Vec::len) as u32;
        let state = if sides == 0 { OFF } else { ctx.chance.below(sides) as i32 };
        let first = *first.get_or_insert(state);
        // Java goes on to compare with the next die when this one is not a die.
        equal &= first == state;
        effects.push(Effect::RollDie { site, state });
    }
    effects.push(Effect::SetDiceEqual(equal));
    effects
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Choice>> {
    let args = b.args(call);
    let texts = |one: &str, several: &str| -> Result<Vec<Proposal>> {
        let texts: Vec<Arc<str>> = match args.has(several) {
            true => args.get(several)?,
            false => vec![args.get(one)?],
        };
        Ok(texts.into_iter().map(|text| (text.clone(), b.proposal(&text))).collect())
    };
    let mut words = call.words();
    let (name, word) = match call.name() {
        "Move" => (words.next().unwrap_or(""), words.next().unwrap_or("")),
        name => (name, words.next().unwrap_or("")),
    };
    Ok(Some(match (name, word) {
        ("Select", _) => Choice::Select(Box::new(Select {
            from: args.get("from")?,
            to: args.get("to")?,
            mover: args.get("mover")?,
        })),
        ("Propose", _) if call.name() == "Move" => Choice::Propose(texts("message", "messages")?),
        ("Vote", _) if call.name() == "Move" => Choice::Vote(texts("message", "messages")?),
        ("Propose", _) => Choice::Propose(texts("proposition", "propositions")?),
        ("Vote", _) => Choice::Vote(texts("vote", "votes")?),
        ("Bet", _) => {
            Choice::Bet { player: args.one_of(&["who", "role"])?, amounts: args.get("range")? }
        }
        ("Swap", "Players") => {
            let player = |number, role| args.one_of(&[number, role]);
            Choice::SwapPlayers(player("player1", "role1")?, player("player2", "role2")?)
        }
        ("Swap", "Pieces") => {
            Choice::SwapPieces(args.or("locA", Int::last_from())?, args.or("locB", Int::last_to())?)
        }
        ("Roll", _) => Choice::Roll,
        ("Note", _) => Choice::Note {
            from: args.get("player")?,
            to: args.or("to", Who::Role(Role::All))?,
            message: message(call, b)?,
        },
        _ => return Ok(None),
    }))
}

fn message(call: &Call, b: &Builder<'_>) -> Result<Message> {
    let args = b.args(call);
    let forms = [
        args.get::<Option<_>>("message")?.map(Message::Text),
        args.get::<Option<_>>("messageInt")?.map(Message::Int),
        args.get::<Option<_>>("messageIntArray")?.map(Message::Numbers),
        args.get::<Option<_>>("messageFloat")?.map(Message::Float),
        args.get::<Option<_>>("messageBoolean")?.map(Message::Bool),
        args.get::<Option<_>>("messageRegion")?.map(Message::Sites),
        args.get::<Option<_>>("messageRange")?.map(Message::Range),
        args.get::<Option<_>>("messageDirection")?.map(Message::Directions),
    ];
    forms.into_iter().flatten().next().ok_or_else(|| b.unsupported(call))
}
