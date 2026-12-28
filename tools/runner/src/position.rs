//! Writes down a position with the names and the order that Java's traces use.

use ludii_core::game::{Flags, Game, Match, MatchTrial};
use ludii_core::play::{Ending, Play, Standing};
use ludii_core::site::SiteType;
use ludii_core::state::{Container, Secret, State};

use crate::json::Json;

type Fields = Vec<(&'static str, Json)>;

/// Everything that decides how a game goes on. In a match this is the round being played, and
/// `match` holds the results of the rounds before it.
pub(crate) fn fields(game: &Match, trial: &MatchTrial) -> Fields {
    let (rules, play) = (game.game(trial), trial.play());
    let (state, standing) = (&play.state, &play.standing);
    let turn = &state.turn;
    let players = standing.players() as usize;
    let mut fields = vec![];
    if play.tally.is_some() {
        fields.push(("match", rounds(trial)));
    }
    fields.extend([
        ("mover", turn.mover.into()),
        ("next", turn.next.into()),
        ("prev", turn.prev.into()),
        ("phases", each(players, |p| state.players.phase(p))),
    ]);
    fields.extend(results(standing, rules.flags.has(Flags::SCORE)));
    if rules.flags.has(Flags::PAYOFF) {
        let paid = |p| standing.payoffs.get(p).copied().unwrap_or(0.0);
        fields.push(("payoffs", each(players, paid)));
    }
    fields.extend([("counter", turn.counter.into()), ("tempValue", state.temp().into())]);
    fields.extend(optional(rules, state, players));
    fields.extend([
        ("agents", each(players, |p| state.players.agent(p).map_or(-1, |agent| agent as i32))),
        ("remembered", numbers(state.memory.values())),
        ("numTurn", (turn.number as usize).into()),
        ("numTurnSamePlayer", (turn.same_player_turns as usize).into()),
        ("numConsecutivePasses", (turn.passes as usize).into()),
        ("stalemated", those(players, |p| state.players.is_stalemated(p))),
        ("triggered", those(players, |p| state.players.is_triggered(p))),
        ("owned", owned(rules, play)),
        ("containers", containers(rules, state)),
    ]);
    fields
}

fn numbers(values: &[i32]) -> Json {
    values.iter().copied().collect()
}

fn each<T: Into<Json>>(players: usize, value: impl Fn(usize) -> T) -> Json {
    Json::List((1..=players).map(|player| value(player).into()).collect())
}

fn those(players: usize, test: impl Fn(usize) -> bool) -> Json {
    (1..=players).filter(|&player| test(player)).collect()
}

/// The results of the rounds so far.
fn rounds(trial: &MatchTrial) -> Json {
    // Our last round is not an earlier one, even when the match is over.
    let completed = trial.earlier().len() + usize::from(trial.is_over());
    let mut fields = vec![
        ("instance", trial.round().into()),
        ("completed", completed.into()),
        ("instanceMoves", trial.play().moves.len().into()),
    ];
    // Java keeps a score for every match, whether or not its games do.
    fields.extend(results(trial.standing(), true));
    Json::Object(fields.into_iter().map(|(name, value)| (name.to_owned(), value)).collect())
}

fn results(standing: &Standing, scored: bool) -> Fields {
    let players = standing.players() as usize;
    let mut fields = vec![("active", each(players, |p| standing.is_active(p as i32)))];
    if scored {
        fields.push(("scores", each(players, |p| standing.scores[p])));
    }
    fields.extend([
        ("ranking", each(players, |p| standing.ranks[p])),
        ("over", standing.outcome.is_some().into()),
        ("winners", numbers(&standing.winners)),
        ("losers", numbers(&standing.losers)),
    ]);
    if let Some(outcome) = standing.outcome {
        let ending = match outcome.ending {
            Ending::Natural => "NaturalEnd",
            Ending::MoveLimit => "MoveLimit",
            Ending::TurnLimit => "TurnLimit",
        };
        fields.push(("winner", outcome.winner.into()));
        fields.push(("endType", Json::Text(ending.into())));
    }
    fields
}

/// What only some games keep.
fn optional(game: &Game, state: &State, players: usize) -> Fields {
    let (memory, features) = (&state.memory, state.layout().features());
    let flags = &features.flags;
    let mut fields = vec![];
    if flags.pending {
        fields.push(("pendingValues", numbers(state.pending.values())));
    }
    if flags.bet {
        fields.push(("pot", state.pot.into()));
        fields.push(("amounts", each(players, |p| state.players.amount(p))));
    }
    if (1..=players).any(|p| state.players.value(p) != -1) {
        fields.push(("playerValues", each(players, |p| state.players.value(p))));
    }
    if flags.team {
        fields.push(("teams", each(players, |p| state.players.team(p).unwrap_or(0))));
    }
    if !features.dice_hands.is_empty() {
        let dice = state.dice.current.iter().map(|hand| numbers(hand)).collect();
        fields.push(("currentDice", Json::List(dice)));
        fields.push(("sumDice", numbers(&state.dice.sum)));
        fields.push(("diceAllEqual", state.dice.all_equal.into()));
    }
    if flags.vote {
        fields.push(("votes", numbers(&memory.votes)));
        fields.push(("propositions", numbers(&memory.propositions)));
        fields.push(("isDecided", memory.decided.into()));
    }
    if flags.remembering {
        let mut names = memory.names();
        names.sort_unstable();
        let lists = names.into_iter().map(|name| (name.to_owned(), numbers(memory.named(name))));
        fields.push(("rememberedNamed", Json::Object(lists.collect())));
    }
    if flags.value_map {
        let values = memory.named_values().map(|(name, value)| (name.to_owned(), value.into()));
        fields.push(("valueMap", Json::Object(values.collect())));
    }
    if game.flags.has(Flags::NOTE) {
        let notes = memory.notes().map(|(turn, player, text)| {
            Json::object([
                ("move", (turn as usize).into()),
                ("player", player.into()),
                ("note", Json::Text(text.to_owned())),
            ])
        });
        fields.push(("notes", Json::List(notes.collect())));
    }
    if flags.visited {
        fields.push(("visited", numbers(&memory.visited().collect::<Vec<_>>())));
    }
    if flags.card {
        fields.push(("trump", state.trump.into()));
    }
    if flags.sequence_capture {
        fields.push(("sitesToRemove", numbers(memory.to_remove())));
    }
    if features.large.has_dominoes() {
        fields.push(("remainingDominoes", numbers(&memory.dominoes)));
    }
    if memory.stored_key != 0 {
        fields.push(("storedStateMatches", (memory.stored_key == state.positional_key()).into()));
    }
    if !state.tracks.is_empty() {
        fields.push(("onTrack", on_track(state)));
    }
    fields
}

/// Where each component stands on each track, and how often.
fn on_track(state: &State) -> Json {
    let components = state.layout().features().owners.len();
    let mut found = vec![];
    for track in 0..state.tracks.len() {
        for component in 0..components {
            let what = component as i32;
            let positions = state.tracks.positions_with(track, what);
            let at: Vec<Json> = positions
                .map(|at| Json::List(vec![at.into(), state.tracks.count(track, what, at).into()]))
                .collect();
            if !at.is_empty() {
                found.push(Json::object([
                    ("track", track.into()),
                    ("component", component.into()),
                    ("at", Json::List(at)),
                ]));
            }
        }
    }
    Json::List(found)
}

/// The sites of each player's components.
fn owned(game: &Game, play: &Play) -> Json {
    let mut found = vec![];
    for player in 0..=play.standing.players() as usize + 1 {
        for component in 1..game.equipment.components.len() {
            let at = play.state.owned.locations(player, component as i32);
            if at.is_empty() {
                continue;
            }
            let at = at.iter().map(|location| {
                Json::List(vec![location.site.into(), location.level.into(), name(location.kind)])
            });
            found.push(Json::object([
                ("player", player.into()),
                ("component", component.into()),
                ("at", at.collect()),
            ]));
        }
    }
    Json::List(found)
}

fn name(kind: SiteType) -> Json {
    Json::Text(format!("{kind:?}"))
}

fn containers(game: &Game, state: &State) -> Json {
    let board = &game.equipment.board.topology;
    let flags = &state.layout().features().flags;
    let containers = game.equipment.containers.iter().enumerate().filter_map(|(index, shape)| {
        let container = state.container(index)?;
        let mut entries = vec![
            ("container".to_owned(), index.into()),
            ("name".to_owned(), Json::Text(shape.name.clone())),
        ];
        // Java stores only cells in every container but the board.
        let kinds: Vec<SiteType> =
            container.kinds().filter(|&kind| index == 0 || kind == SiteType::Cell).collect();
        if index == 0 && !flags.puzzle {
            let empty = kinds.iter().filter(|&&kind| !board.elements(kind).is_empty());
            let empty =
                empty.map(|&kind| (format!("{kind:?}"), container.empty_sites(kind).collect()));
            entries.push(("empty".to_owned(), Json::Object(empty.collect())));
            if flags.boardless {
                let playable = (0..shape.sites as i32).filter(|&site| container.is_playable(site));
                entries.push(("playable".to_owned(), playable.collect()));
            }
        }
        for &kind in &kinds {
            let sites = match index {
                0 => 0..board.elements(kind).len(),
                _ => shape.first_site..shape.first_site + shape.sites,
            };
            let found: Vec<Json> = match flags.puzzle {
                true => sites.map(|site| variable(container, kind, site)).collect(),
                false => sites.flat_map(|site| contents(state, container, kind, site)).collect(),
            };
            if !found.is_empty() {
                entries.push((format!("{kind:?}"), Json::List(found)));
            }
        }
        Some(Json::Object(entries))
    });
    Json::List(containers.collect())
}

/// What a variable of a puzzle can still be.
fn variable(container: &Container, kind: SiteType, site: usize) -> Json {
    let at = site as i32;
    Json::object([
        ("site", site.into()),
        ("resolved", container.is_resolved(kind, at).into()),
        ("values", container.values(kind, at).map(|value| value as usize).collect()),
    ])
}

/// What is on a site, from the bottom up. Sites with nothing to tell are left out.
fn contents(state: &State, container: &Container, kind: SiteType, site: usize) -> Vec<Json> {
    let (at, layout) = (site as i32, state.layout());
    let levels = if layout.is_stacking() { container.stack_size(kind, at) } else { 1 };
    let level = |level: usize| {
        let hidden = match layout.features().flags.hidden {
            true => hidden(container, kind, at, level, layout.features().players),
            false => vec![],
        };
        let values = [
            ("who", container.who_at(kind, at, level)),
            ("what", container.what_at(kind, at, level)),
            ("count", container.count(kind, at)),
            ("state", container.state_at(kind, at, level)),
            ("rotation", container.rotation_at(kind, at, level)),
            ("value", container.value_at(kind, at, level)),
        ];
        if !layout.is_stacking() && values.iter().all(|&(_, value)| value == 0) && hidden.is_empty()
        {
            return None;
        }
        let mut entries =
            vec![("site".to_owned(), site.into()), ("level".to_owned(), level.into())];
        entries.extend(values.map(|(name, value)| (name.to_owned(), value.into())));
        if !hidden.is_empty() {
            entries.push(("hidden".to_owned(), Json::Object(hidden)));
        }
        Some(Json::Object(entries))
    };
    (0..levels).filter_map(level).collect()
}

/// Which players cannot see what.
fn hidden(
    container: &Container,
    kind: SiteType,
    site: i32,
    level: usize,
    players: usize,
) -> Vec<(String, Json)> {
    let secrets = [
        ("all", Secret::All),
        ("what", Secret::What),
        ("who", Secret::Who),
        ("state", Secret::State),
        ("rotation", Secret::Rotation),
        ("value", Secret::Value),
        ("count", Secret::Count),
    ];
    let from = secrets.map(|(name, secret)| {
        let blind = |&player: &usize| container.is_hidden(kind, site, level, player, secret);
        (name.to_owned(), (1..=players).filter(blind).collect::<Vec<_>>())
    });
    let some = from.into_iter().filter(|(_, players)| !players.is_empty());
    some.map(|(name, players)| (name, players.into_iter().collect())).collect()
}
