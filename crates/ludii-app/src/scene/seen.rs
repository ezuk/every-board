//! What one viewer may know about the pieces on a site.

use ludii_core::equipment::{ComponentKind, ContainerKind};
use ludii_core::game::{Flags, Game};
use ludii_core::play::{DiceSet, Effect, Move, Place, Play};
use ludii_core::site::SiteType;
use ludii_core::state::Secret;

/// One piece as a viewer sees it. A value the viewer may not know is `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Seen {
    /// The number of the component.
    pub(crate) what: Option<usize>,
    /// The number of the player who owns it.
    pub(crate) who: Option<i32>,
    /// Its local state.
    pub(crate) state: Option<i32>,
    /// Its value.
    pub(crate) value: Option<i32>,
    /// How far it is turned.
    pub(crate) rotation: Option<i32>,
}

/// Whether a game is a deduction puzzle, which gives its sites ranges of values to choose from.
pub(crate) fn is_puzzle(game: &Game) -> bool {
    game.layout.features().ranges != Default::default()
}

/// A position together with who looks at it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sight<'a> {
    pub(crate) game: &'a Game,
    pub(crate) play: &'a Play,
    /// The moves that can be made, which hold the dice thrown for this turn.
    pub(crate) legal: &'a [Move],
    /// The player who looks. Without one everything can be seen. Player 0 is nobody, and sees only
    /// what is hidden from no player.
    pub(crate) viewer: Option<usize>,
}

impl Sight<'_> {
    fn is_secret(&self, kind: SiteType, site: i32, level: usize, secret: Secret) -> bool {
        let state = &self.play.state;
        let Some(viewer) = self.viewer else { return false };
        let Some(container) = state.container(state.container_index(kind, site)) else {
            return false;
        };
        let viewers =
            if viewer == 0 { 1..=state.layout().features().players } else { viewer..=viewer };
        viewers.into_iter().any(|viewer| container.is_hidden(kind, site, level, viewer, secret))
    }

    /// Whether a site can be marked as part of the last move: unless something there is secret and
    /// the viewer sees no difference, so that only the mark would tell them.
    pub(crate) fn may_mark(&self, before: &Sight<'_>, kind: SiteType, site: i32) -> bool {
        let is_open = |sight: &Sight<'_>| !sight.has_secret(kind, site);
        is_open(self) && is_open(before) || self.shown(kind, site) != before.shown(kind, site)
    }

    /// Everything that the viewer sees on a site.
    fn shown(&self, kind: SiteType, site: i32) -> (Vec<Seen>, Option<i32>) {
        let pieces: Vec<Seen> = self.levels(kind, site).map(|(_, piece)| piece).collect();
        let count = if pieces.is_empty() { None } else { self.count(kind, site) };
        (pieces, count)
    }

    /// Whether the viewer may not know something about what is on a site.
    fn has_secret(&self, kind: SiteType, site: i32) -> bool {
        let levels = 0..self.height(kind, site).max(1);
        levels.into_iter().any(|level| self.has_secret_at(kind, site, level))
    }

    fn has_secret_at(&self, kind: SiteType, site: i32, level: usize) -> bool {
        Secret::ALL.into_iter().any(|secret| self.is_secret(kind, site, level, secret))
    }

    /// The position without the pieces that the viewer may not know everything about. Rules that
    /// are only there to be drawn look at this one, so that no picture gives a secret away.
    pub(crate) fn known(&self) -> Play {
        let mut known = self.play.clone();
        if self.viewer.is_none() || !self.game.flags.has(Flags::HIDDEN) {
            return known;
        }
        let equipment = &self.game.equipment;
        let board = SiteType::ALL.into_iter().flat_map(|kind| {
            let sites = 0..equipment.board.topology.elements(kind).len() as i32;
            sites.map(move |site| (kind, site))
        });
        let beside = equipment.containers.iter().skip(1).flat_map(|container| container.numbers());
        for (kind, site) in board.chain(beside.map(|site| (SiteType::Cell, site))) {
            for level in (0..self.height(kind, site)).rev() {
                if self.has_secret_at(kind, site, level) {
                    let at = Place::at_level(kind, site, level as i32);
                    known.change(&Effect::Remove(at), &DiceSet::default());
                }
            }
        }
        known
    }

    /// How many levels a site has. A site without stacks has one if there is a piece on it.
    pub(crate) fn height(&self, kind: SiteType, site: i32) -> usize {
        let height = self.play.state.stack_size(kind, site);
        height.max(usize::from(self.play.state.what(kind, site) != 0))
    }

    /// The levels of a site that the viewer knows of, from the lowest to the highest.
    pub(crate) fn levels(&self, kind: SiteType, site: i32) -> impl Iterator<Item = (usize, Seen)> {
        let levels = 0..self.height(kind, site);
        levels.filter_map(move |level| Some((level, self.piece(kind, site, level)?)))
    }

    /// The piece at one level, or `None` if there is none or the viewer may not know of it.
    pub(crate) fn piece(&self, kind: SiteType, site: i32, level: usize) -> Option<Seen> {
        let state = &self.play.state;
        let what = usize::try_from(state.what_at(kind, site, level)).ok().filter(|&w| w > 0)?;
        if self.is_secret(kind, site, level, Secret::All) {
            return None;
        }
        let known = |secret| !self.is_secret(kind, site, level, secret);
        let shown = self.thrown(site).unwrap_or_else(|| state.state_at(kind, site, level));
        Some(Seen {
            what: known(Secret::What).then_some(what),
            who: known(Secret::Who).then(|| state.who_at(kind, site, level)),
            state: known(Secret::State).then_some(shown),
            value: known(Secret::Value).then(|| state.value_at(kind, site, level)),
            rotation: known(Secret::Rotation).then(|| state.rotation_at(kind, site, level)),
        })
    }

    /// Whether the game is a deduction puzzle, whose sites have values instead of pieces.
    pub(crate) fn is_puzzle(&self) -> bool {
        is_puzzle(self.game)
    }

    /// The value on a site of a deduction puzzle, once only one is left. Sites of a kind that the
    /// puzzle is not about have none.
    pub(crate) fn answer(&self, at: Place) -> Option<u32> {
        if at.kind != self.game.equipment.board.default_site {
            return None;
        }
        let board = self.play.state.container(0)?;
        let mut values = board.values(at.kind, at.site);
        values.next().filter(|_| values.next().is_none())
    }

    /// Whether the value on a site of a deduction puzzle was there from the start.
    pub(crate) fn is_given(&self, at: Place) -> bool {
        let setup = self.play.moves.iter().take(self.play.setup_moves);
        setup.flat_map(|given| &given.actions).any(|action| match action.effect {
            Effect::Solve { at: given, .. } => super::same_site(given, at),
            _ => false,
        })
    }

    /// How many pieces are counted on a site, or `None` if the viewer may not know. The state of a
    /// domino has another number there, and it is always one piece.
    pub(crate) fn count(&self, kind: SiteType, site: i32) -> Option<i32> {
        let secret = self.is_secret(kind, site, 0, Secret::Count);
        let what = usize::try_from(self.play.state.what(kind, site)).unwrap_or(0);
        let piece = self.game.equipment.components.get(what);
        let is_domino = piece.is_some_and(|c| matches!(c.kind, ComponentKind::Domino(..)));
        (!secret).then(|| if is_domino { 1 } else { self.play.state.count(kind, site) })
    }

    /// Whether the site holds a die whose throw has been used.
    pub(crate) fn is_used_die(&self, site: i32) -> bool {
        let Ok(site) = usize::try_from(site) else { return false };
        let containers = &self.game.equipment.containers;
        let mut hands = containers.iter().filter(|c| matches!(c.kind, ContainerKind::Dice { .. }));
        let Some((hand, container)) =
            hands.by_ref().enumerate().find(|(_, c)| c.numbers().contains(&(site as i32)))
        else {
            return false;
        };
        let current = self.play.state.dice.current.get(hand);
        let left = current.and_then(|dice| dice.get(site - container.first_site));
        // A die that has not been thrown since it was used still shows its face.
        let state = self.play.state.state(SiteType::Cell, site as i32);
        let what = usize::try_from(self.play.state.what(SiteType::Cell, site as i32)).unwrap_or(0);
        let component = self.game.equipment.components.get(what);
        let shown = component.and_then(|die| die.faces().get(usize::try_from(state).ok()?));
        self.thrown(site as i32).is_none()
            && left == Some(&0)
            && shown.is_some_and(|&value| value != 0)
    }

    /// Whether a player has the ring of a hole: by the player's value, or by the hole's state.
    pub(crate) fn hole_owner(&self, site: i32, by_value: bool, by_state: bool) -> Option<i32> {
        let players = self.game.layout.features().players as i32;
        let state = &self.play.state;
        let secret = self.is_secret(SiteType::Vertex, site, 0, Secret::State);
        let held = state.state(SiteType::Vertex, site);
        if by_state && !secret && (1..=players).contains(&held) {
            return Some(held);
        }
        let values = |player: &i32| state.players.value(*player as usize) == site;
        by_value.then(|| (1..=players).find(values)).flatten()
    }

    /// The face that a die shows for the coming turn. Every legal move holds the same throw.
    fn thrown(&self, site: i32) -> Option<i32> {
        self.legal.first()?.actions.iter().find_map(|action| match action.effect {
            Effect::RollDie { site: die, state } if die == site => Some(state),
            _ => None,
        })
    }
}
