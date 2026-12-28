//! Tracks: the routes that pieces follow round a board.

use super::relations::Relation;
use super::topology::Topology;
use super::value::{flag, given, int, list};
use super::work::{MAX_ELEMENTS, Work, invalid, too_large, unsupported};
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::rules::Role;
use crate::site::SiteType;

/// The site number that stands for leaving the board at the end of a track.
pub const END: i32 = -2;

/// One stop on a track. Missing neighbours are -1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    /// The site, or [`END`].
    pub site: i32,
    /// The site before it.
    pub previous: i32,
    /// The place on the track of the site before it.
    pub previous_index: i32,
    /// The site after it.
    pub next: i32,
    /// The place on the track of the site after it.
    pub next_index: i32,
    /// How many extra moves it takes to get past.
    pub bump: i32,
}

/// A route round the board.
#[derive(Clone, Debug)]
pub struct Track {
    /// Its name.
    pub name: String,
    /// The player who uses it, or 0 for everyone.
    pub owner: i32,
    /// Whether the end leads back to the start.
    pub looped: bool,
    /// Whether it can only be followed forwards.
    pub directed: bool,
    /// Whether it passes some site twice.
    pub crosses_itself: bool,
    /// Its stops in order.
    pub stops: Vec<Stop>,
}

impl Track {
    /// The first place on the track where `site` is.
    pub fn index_of(&self, site: i32) -> Option<usize> {
        self.stops.iter().position(|stop| stop.site == site)
    }
}

/// The tracks written for a board, in order.
pub(super) fn tracks(
    call: &Call,
    topology: &Topology,
    site: SiteType,
    work: Work,
) -> Result<Vec<Track>, Error> {
    let written: &[Arg] = match (given(call, "tracks"), given(call, "track")) {
        (Some(all), _) => list(all)?,
        (None, Some(one)) => std::slice::from_ref(one),
        (None, None) => &[],
    };
    let mut found = vec![];
    for arg in written {
        let Arg::Call(track) = arg else { return Err(invalid("Expected a track")) };
        found.push(read(track, topology, site, work)?);
    }
    Ok(found)
}

fn read(call: &Call, topology: &Topology, site: SiteType, work: Work) -> Result<Track, Error> {
    let name = match call.arg("name") {
        Arg::Text(name) => name.clone(),
        _ => "Track".to_owned(),
    };
    let owner = match (given(call, "owner"), call.arg("role")) {
        (Some(owner), _) => int(owner, work)?,
        (None, Arg::Word(role)) => Role::from_name(role.name).map_or(0, Role::owner),
        _ => 0,
    };
    let sites = if let Some(written) = given(call, "track") {
        list(written)?.iter().map(|arg| int(arg, work)).collect::<Result<_, _>>()?
    } else {
        let Some(Arg::Text(route)) = given(call, "trackDirection") else {
            return Err(unsupported("TrackStep"));
        };
        if site == SiteType::Edge {
            return Err(invalid("A track cannot run along edges"));
        }
        follow(route, topology, site, work)?
    };
    let looped = flag(call, "loop", false)?;
    let directed = flag(call, "directed", false)?;
    Track::new(name, owner, looped, directed, &sites, work)
}

/// The sites passed by a route such as `0,N3,E,12,End`.
fn follow(route: &str, topology: &Topology, kind: SiteType, work: Work) -> Result<Vec<i32>, Error> {
    let bad = |step: &str| invalid(format!("The step {step} is wrong in a track"));
    let is_number = |step: &str| step.bytes().all(|b| b.is_ascii_digit());
    let count = topology.elements(kind).len();
    // Java drops empty steps at the end.
    let mut steps = route.trim_end_matches(',').split(',');
    let first = steps.next().filter(|step| is_number(step)).ok_or_else(|| bad(route))?;
    let number = |step: &str| step.parse::<i32>().map_err(|_| bad(step));
    let on_board = |site: i32| usize::try_from(site).is_ok_and(|s| s < count).then_some(site);
    let start = number(first)?;
    let (mut sites, mut current) = (vec![start], on_board(start));
    for step in steps {
        work.charge(step.len() + 1)?;
        if is_number(step) {
            let site = number(step)?;
            current = on_board(site);
            sites.push(site);
        } else if step == "End" {
            sites.push(END);
        } else {
            let from = current.ok_or_else(|| bad(step))?;
            let way: String = step.chars().filter(|c| !c.is_ascii_digit()).collect();
            let size = if way.len() == step.len() {
                None
            } else {
                Some(number(step.get(way.len()..).ok_or_else(|| bad(step))?)?)
            };
            let supported = topology.directions(kind, Relation::All);
            let facing = supported.iter().find(|f| f.direction().name() == way);
            let facing = facing.ok_or_else(|| bad(step))?;
            let limit = size.map_or(usize::MAX, |size| size.max(0) as usize);
            for radial in topology.radials(kind, from, facing.direction()) {
                for &site in radial.sites().iter().skip(1).take(limit) {
                    work.charge(1)?;
                    if sites.len() >= MAX_ELEMENTS {
                        return Err(too_large("A track has too many stops"));
                    }
                    current = Some(site);
                    sites.push(site);
                }
            }
        }
    }
    Ok(sites)
}

impl Track {
    /// Makes a track from the sites it passes. A site written twice in a row is a bump.
    pub(super) fn new(
        name: String,
        owner: i32,
        looped: bool,
        directed: bool,
        sites: &[i32],
        work: Work,
    ) -> Result<Self, Error> {
        work.charge(sites.len() + 1)?;
        let mut kept: Vec<(i32, i32)> = vec![];
        let mut bump = 0;
        let mut bumped = false;
        for (i, &site) in sites.iter().enumerate() {
            if sites.get(i + 1) == Some(&site) {
                bumped = true;
                bump += 1;
            } else {
                kept.push((site, bump));
                bump = 0;
            }
        }
        let count = kept.len();
        if count == 1 {
            return Err(invalid("A track needs at least two sites"));
        }
        let at = |i: usize| (kept[i].0, i as i32);
        let stops = kept
            .iter()
            .enumerate()
            .map(|(i, &(site, bump))| {
                let none = (-1, -1);
                let last = i + 1 == count;
                let before = match i {
                    0 if looped => at(count - 1),
                    0 => none,
                    _ if directed && !last => none,
                    _ => at(i - 1),
                };
                let after = match last {
                    true if looped => at(0),
                    true => none,
                    false => at(i + 1),
                };
                let ((previous, previous_index), (next, next_index)) = (before, after);
                Stop { site, previous, previous_index, next, next_index, bump }
            })
            .collect();
        let mut seen: Vec<i32> = kept.iter().map(|stop| stop.0).collect();
        seen.sort_unstable();
        let crosses_itself = !bumped && seen.windows(2).any(|pair| pair[0] == pair[1]);
        Ok(Self { name, owner, looped, directed, crosses_itself, stops })
    }
}
