//! Where each player's pieces are. The order of these lists decides the order of moves, so it
//! follows Java's five `Owned` classes exactly, including entries that go stale.

use std::ops::Range;
use std::sync::Arc;

use super::bits::Bits;
use super::kept::{Kept, Rewind};
use super::layout::{Flags, Layout, MAX_SITES};
use super::site::SiteType;

/// One remembered position of a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    /// Site number.
    pub site: i32,
    /// Level in the stack; 0 where nothing stacks.
    pub level: i32,
    /// Site type.
    pub kind: SiteType,
}

/// How the lists of each player's pieces behave: which of Java's `Owned` classes applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ownership {
    /// Cell games with stacks.
    CellStacking,
    /// Cell games without stacks.
    CellFlat,
    /// Vertex games where each player owns one kind of piece: one list per player.
    VertexSingle,
    /// Other vertex games without stacks.
    VertexFlat,
    /// Everything else.
    Full,
}

impl Ownership {
    pub(crate) fn choose(flags: &Flags, stacking: bool, slots: &Slots) -> Self {
        let only_cells = flags.cell && !flags.edge && !flags.vertex;
        let only_vertices = !flags.cell && !flags.edge && flags.vertex;
        match (only_cells, only_vertices && !stacking) {
            (true, _) if stacking => Self::CellStacking,
            (true, _) => Self::CellFlat,
            (_, true) if slots.components.iter().all(|c| c.len() <= 1) => Self::VertexSingle,
            (_, true) => Self::VertexFlat,
            _ => Self::Full,
        }
    }

    fn is_flat(self) -> bool {
        matches!(self, Self::CellFlat | Self::VertexSingle | Self::VertexFlat)
    }

    /// The only kind of site that the lists know, if there is just one.
    fn kind(self) -> Option<SiteType> {
        match self {
            Self::CellStacking | Self::CellFlat => Some(SiteType::Cell),
            Self::VertexSingle | Self::VertexFlat => Some(SiteType::Vertex),
            Self::Full => None,
        }
    }
}

/// Which list of each player holds each component.
#[derive(Debug)]
pub(crate) struct Slots {
    /// For each player, the components they own, ascending. Player 0 owns the empty component 0.
    components: Vec<Vec<usize>>,
    /// Where the lists of each player start among all lists, and where the last ones end.
    first: Vec<usize>,
    /// The owner of each component, and its list.
    lists: Vec<Option<(usize, usize)>>,
}

impl Slots {
    pub(crate) fn new(players: usize, owners: &[u8]) -> Self {
        let owned = |p| {
            let mine = owners.iter().enumerate().filter(|&(_, &o)| usize::from(o) == p);
            mine.map(|(component, _)| component).collect()
        };
        let components: Vec<Vec<usize>> = (0..players + 2).map(owned).collect();
        let mut first = vec![0];
        for mine in &components {
            first.push(first.last().copied().unwrap_or(0) + mine.len().max(1));
        }
        let mut lists = vec![None; owners.len()];
        for (player, mine) in components.iter().enumerate() {
            for (list, &component) in (first[player]..).zip(mine) {
                lists[component] = Some((player, list));
            }
        }
        Self { components, first, lists }
    }

    /// The numbers of a player's lists.
    fn lists_of(&self, player: usize) -> Range<usize> {
        let ends = self.first.windows(2).nth(player);
        ends.map_or(0..0, |ends| ends[0]..ends[1])
    }

    /// The number of the list of a component, if it belongs to this player.
    fn list_of(&self, player: usize, component: i32) -> Option<usize> {
        let (owner, list) = (*self.lists.get(usize::try_from(component).ok()?)?)?;
        (owner == player).then_some(list)
    }
}

/// The pieces each player owns, player 0 being neutral and the last one shared.
///
/// Calls that name a component its player does not own are ignored, as are unknown players.
#[derive(Clone, Debug, PartialEq)]
pub struct Owned {
    layout: Arc<Layout>,
    /// Player by player, one for each of the player's components. A copy shares each list until
    /// it is written to.
    lists: Arc<Kept<Arc<Vec<Location>>>>,
}

impl Owned {
    pub(crate) fn new(layout: Arc<Layout>) -> Self {
        let count = layout.slots.first.last().copied().unwrap_or(0);
        Self { layout, lists: Arc::new(vec![Arc::default(); count].into()) }
    }

    pub(crate) fn each_list(&mut self, act: &mut dyn FnMut(&mut dyn Rewind)) {
        let lists: &mut Kept<_> = Arc::make_mut(&mut self.lists);
        act(lists);
    }

    /// Whether nothing can lie on anything else, and all sites are of one kind.
    pub(crate) fn is_flat(&self) -> bool {
        self.layout.owned_rule.is_flat()
    }

    /// The components a player owns, ascending.
    pub fn components(&self, player: usize) -> &[usize] {
        self.layout.slots.components.get(player).map_or(&[], Vec::as_slice)
    }

    /// The list that an edit of this component goes to.
    fn list(&mut self, player: usize, component: i32) -> Option<&mut Vec<Location>> {
        let slots = &self.layout.slots;
        let at = match self.layout.owned_rule {
            Ownership::VertexSingle => slots.lists_of(player).next()?,
            _ => slots.list_of(player, component)?,
        };
        Arc::make_mut(&mut self.lists).edit(at).map(Arc::make_mut)
    }

    /// The positions recorded for a component, in order, repeats included.
    pub fn locations(&self, player: usize, component: i32) -> &[Location] {
        let list = self.layout.slots.list_of(player, component).and_then(|at| self.lists.get(at));
        list.map_or(&[], |list| list.as_slice())
    }

    /// The sites of the listed positions, each once. Only Java's flat classes keep repeats.
    fn sites_of<'a>(&self, locations: impl Iterator<Item = &'a Location> + Clone) -> Vec<i32> {
        let sites = locations.map(|location| location.site);
        if self.layout.owned_rule.is_flat() {
            return sites.collect();
        }
        let highest = sites.clone().max().and_then(|site| usize::try_from(site).ok());
        let mut seen = Bits::new(highest.map_or(0, |site| site + 1));
        let first_time = |&site: &i32| usize::try_from(site).is_ok_and(|site| seen.add(site));
        sites.filter(first_time).collect()
    }

    /// Where a component is.
    pub fn component_sites(&self, player: usize, component: i32) -> Vec<i32> {
        self.sites_of(self.locations(player, component).iter())
    }

    /// The positions of a player's pieces, component by component, repeats included.
    pub(crate) fn everywhere(&self, player: usize) -> impl Iterator<Item = &Location> + Clone {
        let lists = self.lists.get(self.layout.slots.lists_of(player)).into_iter().flatten();
        lists.flat_map(|list| list.iter())
    }

    /// Where a player's pieces are, component by component. Buried pieces are included.
    pub fn sites(&self, player: usize) -> Vec<i32> {
        self.sites_of(self.everywhere(player))
    }

    /// The levels of a component on a site. Java's flat classes keep none.
    pub fn levels(&self, player: usize, component: i32, site: i32) -> Vec<i32> {
        if self.layout.owned_rule.is_flat() {
            return vec![];
        }
        let here = self.locations(player, component).iter().filter(|l| l.site == site);
        here.map(|l| l.level).collect()
    }

    /// Records a piece at the end of its list. Sites that no game can have are ignored, and so is
    /// the kind of site when the lists know only one.
    pub fn add(&mut self, player: usize, component: i32, mut location: Location) {
        location.kind = self.layout.owned_rule.kind().unwrap_or(location.kind);
        let possible = usize::try_from(location.site).is_ok_and(|site| site < 2 * MAX_SITES);
        if let Some(list) = self.list(player, component).filter(|_| possible) {
            list.push(location);
        }
    }

    /// Lists the pieces of each component by where they are, so that the order says nothing about
    /// how they got there.
    pub fn sort(&mut self) {
        let lists = Arc::make_mut(&mut self.lists);
        for at in 0..lists.len() {
            if let Some(list) = lists.edit(at) {
                Arc::make_mut(list).sort_unstable_by_key(|l| (l.kind, l.site, l.level));
            }
        }
    }

    /// Forgets the pieces of a component on a site.
    ///
    /// Flat classes forget one entry and move the last into its place. The others forget them all;
    /// only Java's full class looks at the site type, and `None` matches any.
    pub fn remove(
        &mut self,
        player: usize,
        component: i32,
        site: i32,
        kind: impl Into<Option<SiteType>>,
    ) {
        let (rule, kind) = (self.layout.owned_rule, kind.into());
        let Some(list) = self.list(player, component) else { return };
        if rule.is_flat() {
            if let Some(at) = list.iter().position(|l| l.site == site) {
                list.swap_remove(at);
            }
        } else {
            let any = rule == Ownership::CellStacking || kind.is_none();
            list.retain(|l| l.site != site || !(any || kind == Some(l.kind)));
        }
    }

    /// Forgets a component at one level of a site and lowers whatever was recorded above it.
    pub fn remove_at(
        &mut self,
        player: usize,
        component: i32,
        site: i32,
        level: i32,
        kind: impl Into<Option<SiteType>>,
    ) {
        let kind = kind.into();
        if self.layout.owned_rule.is_flat() {
            return self.remove(player, component, site, kind);
        }
        let Some(left) = self.remove_quietly_counting(player, component, site, level, kind) else {
            return;
        };
        let any = self.layout.owned_rule == Ownership::CellStacking || kind.is_none();
        let layout = self.layout.clone();
        let lists = Arc::make_mut(&mut self.lists);
        for player in 0..layout.slots.components.len() {
            for (slot, at) in layout.slots.lists_of(player).enumerate() {
                // Java compares the list number with the length of the edited list here.
                let skip_type = any || slot >= left;
                let above = |l: &Location| {
                    l.site == site && l.level > level && (skip_type || kind == Some(l.kind))
                };
                if lists.get(at).is_some_and(|list| list.iter().any(above))
                    && let Some(list) = lists.edit(at)
                {
                    Arc::make_mut(list).iter_mut().filter(|l| above(l)).for_each(|l| l.level -= 1);
                }
            }
        }
    }

    /// Forgets a component at one level of a site, leaving other levels as they are.
    pub fn remove_at_quietly(
        &mut self,
        player: usize,
        component: i32,
        site: i32,
        level: i32,
        kind: impl Into<Option<SiteType>>,
    ) {
        let kind = kind.into();
        if self.layout.owned_rule.is_flat() {
            self.remove(player, component, site, kind);
        } else {
            self.remove_quietly_counting(player, component, site, level, kind);
        }
    }

    /// Returns the length of the list afterwards.
    fn remove_quietly_counting(
        &mut self,
        player: usize,
        component: i32,
        site: i32,
        level: i32,
        kind: Option<SiteType>,
    ) -> Option<usize> {
        let any = self.layout.owned_rule == Ownership::CellStacking || kind.is_none();
        let list = self.list(player, component)?;
        list.retain(|l| l.site != site || l.level != level || !(any || kind == Some(l.kind)));
        Some(list.len())
    }
}
