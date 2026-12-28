//! Regions and maps that the equipment gives names to.

mod lists;

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

pub(in crate::rules) use lists::Lists;

use super::kept::is_fixed;
use super::{Args, Build, Builder, Context, Int, Result, Role, Sites, StaticRegion};
use crate::budget::Budget;
use crate::game::Game;
use crate::language::{Arg, Call};
use crate::region::Region;
use crate::site::OFF;

/// Part of the board with a name, an owner or both.
#[derive(Clone, Debug)]
pub struct NamedRegion {
    /// Its name.
    pub name: Arc<str>,
    /// The player it belongs to, or 0.
    pub owner: i32,
    /// The rules for its sites.
    pub(super) sites: Vec<Sites>,
    /// Whether its rules can give something else later in the game.
    pub(super) can_change: bool,
    /// Sites that the author listed, in the order written, which puzzles keep.
    listed: Vec<i32>,
    /// The lists of sites that puzzles go through, such as every row.
    pub(super) lists: Vec<Lists>,
    /// Whether its lists of hinted sites can be of vertices or edges.
    labelled_hints: bool,
    /// Its sites when they were first looked at. They never change after that.
    seen: OnceLock<Seen>,
}

/// The sites of a region at one moment.
#[derive(Clone, Debug)]
struct Seen {
    all: Region,
    /// The sites that each of its rules gave.
    parts: Vec<Region>,
}

/// A table that leads from one number to another.
#[derive(Clone, Debug)]
pub struct Map {
    /// Its name, if it has one.
    pub name: Option<Arc<str>>,
    pairs: Vec<Pair>,
    entries: BTreeMap<i32, i32>,
}

/// Two entries of a [`Map`] before the game is there to work them out.
#[derive(Clone, Debug)]
struct Pair {
    key: Int,
    value: Int,
}

/// The result that maps never give.
const NO_ENTRY: i32 = -99;
/// How many regions can be inside each other.
const DEEPEST: u32 = 50;

/// `(sites "Name")` and the like: regions looked up by name and owner.
#[derive(Clone, Debug)]
pub struct Lookup {
    name: Arc<str>,
    owner: Option<Int>,
}

impl Lookup {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        let mut all = Region::new();
        for region in self.find(ctx) {
            all.add_all(&region.eval(ctx));
        }
        all
    }

    /// Whether a site is in one of the regions. If any region of the game can change, this is the
    /// one way to see regions as they are now.
    pub(super) fn contains(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        let live = self.owner.is_some() && ctx.game.regions.iter().any(|region| region.can_change);
        self.find(ctx).into_iter().any(|region| {
            let region = if live { region.now(ctx) } else { region.eval(ctx) };
            region.contains(site)
        })
    }

    /// With an owner, a part of the name is enough.
    fn find<'a>(&self, ctx: &mut Context<'a>) -> Vec<&'a NamedRegion> {
        let owner = self.owner.as_ref().map(|owner| owner.eval(ctx));
        let game = ctx.game;
        let wanted = |region: &&NamedRegion| match owner {
            Some(owner) => region.owner == owner && region.name.contains(&*self.name),
            None => region.name == self.name,
        };
        game.regions.iter().filter(wanted).collect()
    }

    /// Builds the form of `(sites ...)` that takes an owner, a name or both.
    pub(super) fn build(args: Args<'_>) -> Result<Self> {
        let name = args.or("name", "".into())?;
        Ok(Self { name, owner: args.any(&["player", "role"])? })
    }
}

impl NamedRegion {
    /// Its sites.
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        self.first_look(ctx).map_or_else(Region::new, |seen| seen.all.clone())
    }

    /// The sites that each of its rules gave when they were first looked at.
    pub(super) fn parts(&self, ctx: &mut Context<'_>) -> Vec<Region> {
        self.first_look(ctx).map_or_else(Vec::new, |seen| seen.parts.clone())
    }

    /// What it contained when it was first looked at, unless it needs itself to tell.
    fn first_look(&self, ctx: &mut Context<'_>) -> Option<&Seen> {
        if let Some(seen) = self.seen.get() {
            return Some(seen);
        }
        if ctx.vars.inside_regions == DEEPEST {
            ctx.budget.fail("The regions of this game are made from each other in a circle");
            return None;
        }
        ctx.vars.inside_regions += 1;
        let parts: Vec<Region> = self.sites.iter().map(|sites| sites.eval(ctx)).collect();
        ctx.vars.inside_regions -= 1;
        let mut all = Region::new();
        parts.iter().for_each(|part| all.add_all(part));
        Some(self.seen.get_or_init(|| Seen { all, parts }))
    }

    /// Whether a condition holds for every list of sites that a puzzle looks at here. They are the
    /// lists of each word, or else what the author listed, or what each rule gives now.
    pub(super) fn every_list(
        &self,
        ctx: &mut Context<'_>,
        mut holds: impl FnMut(&mut Context<'_>, Option<StaticRegion>, &[i32]) -> bool,
    ) -> bool {
        if !self.lists.is_empty() {
            let mut words = self.lists.iter();
            return words.all(|of| of.all.iter().all(|sites| holds(ctx, Some(of.word), sites)));
        }
        if !self.listed.is_empty() {
            return holds(ctx, None, &self.listed);
        }
        self.sites.iter().all(|sites| {
            let sites: Vec<i32> = sites.eval(ctx).iter().collect();
            holds(ctx, None, &sites)
        })
    }

    /// Works out the lists that puzzles go through.
    pub(crate) fn fill_lists(&mut self, game: &Game, budget: &Budget) {
        self.lists.iter_mut().for_each(|lists| lists.fill(game, self.labelled_hints, budget));
    }

    /// Whether its rules can give something else later in the game.
    pub(crate) fn changes(&self) -> bool {
        self.can_change
    }

    /// Works the sites out for good.
    pub(crate) fn settle(&self, ctx: &mut Context<'_>) {
        self.eval(ctx);
    }

    /// The sites it held when the game was compiled, for drawing the board.
    pub fn first_sites(&self) -> Option<&Region> {
        self.seen.get().map(|seen| &seen.all)
    }

    /// What its rules say at this moment.
    pub(crate) fn now(&self, ctx: &mut Context<'_>) -> Region {
        self.sites.iter().flat_map(|sites| sites.eval(ctx).iter().collect::<Vec<_>>()).collect()
    }

    /// Reads every `(regions ...)` among the items of a game.
    pub(crate) fn all(items: &Arg, b: &Builder<'_>) -> Result<Vec<Self>> {
        let regions = items.calls().filter(|item| item.path() == "equipment.other.Regions");
        regions.map(|item| Self::build(item, b)).collect()
    }

    fn build(item: &Call, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(item);
        let role: Option<Role> = args.get("role")?;
        let listed: Vec<i32> = args.get("sites")?;
        let sites = match args.has("sites") {
            true => vec![Sites::Const(Arc::new(listed.iter().copied().collect()))],
            false => args.list("regionFn", "regionsFn")?,
        };
        let words: Vec<StaticRegion> = args.list("staticRegion", "staticRegions")?;
        let usual = || match item.arg("role") {
            Arg::Word(word) => format!("Region{}", word.name).into(),
            _ => "RegionP1".into(),
        };
        Ok(Self {
            name: args.get::<Option<Arc<str>>>("name")?.unwrap_or_else(usual),
            owner: match role {
                Some(Role::Shared | Role::All) => b.players + 1,
                role => role.map_or(0, Role::owner),
            },
            sites,
            can_change: !["regionFn", "regionsFn"].iter().all(|&name| is_fixed(item.peek(name))),
            lists: words.into_iter().map(Lists::new).collect(),
            labelled_hints: args.get::<Option<Arc<str>>>("hintRegionLabel")?.is_some(),
            listed,
            seen: OnceLock::new(),
        })
    }
}

impl Map {
    /// Works the entries out. Pairs with a part that does not exist are left out.
    pub(crate) fn fill(&mut self, ctx: &mut Context<'_>) {
        for pair in &self.pairs {
            let (key, value) = (pair.key.eval(ctx), pair.value.eval(ctx));
            if key != OFF && value != OFF {
                self.entries.insert(key, value);
            }
        }
    }

    /// The number that `key` leads to.
    fn get(&self, key: i32) -> Option<i32> {
        self.entries.get(&key).copied().filter(|&value| value != OFF && value != NO_ENTRY)
    }

    /// Reads every `(map ...)` among the items of a game.
    pub(crate) fn all(items: &Arg, b: &Builder<'_>) -> Result<Vec<Self>> {
        let maps = items.calls().filter(|item| item.path() == "equipment.other.Map");
        maps.map(|item| Self::build(item, b)).collect()
    }

    fn build(item: &Call, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(item);
        let pairs = if args.has("pairs") {
            args.get("pairs")?
        } else {
            let (keys, values): (Vec<Int>, Vec<Int>) = (args.get("keys")?, args.get("values")?);
            keys.into_iter().zip(values).map(|(key, value)| Pair { key, value }).collect()
        };
        Ok(Self { name: args.get("name")?, pairs, entries: BTreeMap::new() })
    }
}

impl Context<'_> {
    /// Looks a number up in every map, or in the maps with one name. A number that no map knows
    /// leads to itself.
    pub(super) fn look_up(&self, name: Option<&str>, key: i32) -> i32 {
        let maps = self.game.maps.iter();
        let mut maps = maps.filter(|map| name.is_none() || map.name.as_deref() == name);
        maps.find_map(|map| map.get(key)).unwrap_or(key)
    }
}

impl Build for Pair {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let call = arg.call().ok_or_else(|| b.unexpected(arg, "(pair ...)"))?;
        let equipment = b.equipment;
        let part = |name: &str| match call.arg(name) {
            Arg::Text(text) => {
                let site = equipment.site_called(equipment.default_site(), text);
                let piece = || equipment.components_where(|c| c.name == *text).first().copied();
                let found = if name == "key" || is_coordinate(text) { site } else { piece() };
                Ok(Int::Const(found.unwrap_or(OFF)))
            }
            arg => Int::build(arg, b),
        };
        let value = match call.arg("landmark") {
            Arg::Word(word) => Int::Const(equipment.landmark(word.name).unwrap_or(OFF)),
            _ => part("value")?,
        };
        Ok(Self { key: part("key")?, value })
    }
}

/// Whether a text looks like the coordinate of a site, such as `A1`, `AB1` or, on boards without
/// axes, `1`.
pub(crate) fn is_coordinate(text: &str) -> bool {
    let letters = text.trim_end_matches(|c: char| c.is_ascii_digit()).as_bytes();
    let doubled = letters.len() < 3 || letters[0] == letters[1];
    letters.len() < text.len()
        && letters.len() <= 3
        && doubled
        && letters.iter().all(u8::is_ascii_alphabetic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_coordinates_from_names() {
        for text in ["A1", "c12", "AA3", "AB3", "7", "AAB1"] {
            assert!(is_coordinate(text), "{text}");
        }
        for text in ["", "Home", "ABC1", "AAAA1", "A", "A1B", "B-1"] {
            assert!(!is_coordinate(text), "{text}");
        }
    }
}
