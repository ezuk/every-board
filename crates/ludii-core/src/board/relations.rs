//! Which sites are next to which, and the directions a board has.

use super::lists::Lists;
use super::steps::Steps;
use super::work::Work;
use crate::direction::{Direction, Facing};
use crate::error::Error;
use crate::order::by_number;
use crate::site::SiteType;

/// A way in which one site can be next to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Relation {
    /// Across a side or a corner.
    Adjacent,
    /// Any neighbour at all.
    All,
    /// Across a corner.
    Diagonal,
    /// Sharing a corner without being on its diagonal.
    OffDiagonal,
    /// Across a side.
    Orthogonal,
}

impl Relation {
    /// Every relation.
    pub const ALL: [Self; 5] =
        [Self::Adjacent, Self::All, Self::Diagonal, Self::OffDiagonal, Self::Orthogonal];

    /// The direction that stands for it.
    pub fn direction(self) -> Direction {
        match self {
            Self::Adjacent => Direction::Adjacent,
            Self::All => Direction::All,
            Self::Diagonal => Direction::Diagonal,
            Self::OffDiagonal => Direction::OffDiagonal,
            Self::Orthogonal => Direction::Orthogonal,
        }
    }

    /// The relation a direction stands for, if it stands for one.
    pub fn of(direction: Direction) -> Option<Self> {
        Self::ALL.into_iter().find(|relation| relation.direction() == direction)
    }
}

/// The neighbours and directions of the sites of one kind.
#[derive(Clone, Debug, Default)]
pub(crate) struct Relations {
    /// Neighbours of each site, by [`Relation`].
    neighbours: [Lists<i32>; 5],
    /// Directions of each site, by [`Relation`].
    at_site: [Lists<Facing>; 5],
    /// Directions of the whole board, by [`Relation`].
    anywhere: [Vec<Facing>; 5],
}

impl Relations {
    pub(crate) fn neighbours(&self, site: i32, relation: Relation) -> &[i32] {
        let site = usize::try_from(site).unwrap_or(usize::MAX);
        self.neighbours[relation as usize].get(site)
    }

    pub(crate) fn at_site(&self, site: i32, relation: Relation) -> &[Facing] {
        let site = usize::try_from(site).unwrap_or(usize::MAX);
        self.at_site[relation as usize].get(site)
    }

    pub(crate) fn anywhere(&self, relation: Relation) -> &[Facing] {
        &self.anywhere[relation as usize]
    }

    pub(crate) fn new(steps: &Steps, kind: SiteType, work: Work) -> Result<Self, Error> {
        let mut all = Self::default();
        for site in steps[kind.index()].iter() {
            work.charge(site.len() * Relation::ALL.len() + 1)?;
            for relation in Relation::ALL {
                let n = relation as usize;
                let related = || {
                    site.iter()
                        .filter(|step| step.kind() == kind)
                        .filter(move |step| step.goes_to_kind(relation.direction()))
                };
                // An edge lists every neighbour as adjacent and orthogonal, and none across.
                let listed = match (kind, relation) {
                    (SiteType::Edge, Relation::Diagonal | Relation::OffDiagonal) => vec![],
                    (SiteType::Edge, _) => site
                        .iter()
                        .filter(|step| step.kind() == kind && step.goes_to_kind(Direction::All))
                        .map(|step| step.to())
                        .collect(),
                    _ => related().map(|step| step.to()).collect(),
                };
                all.neighbours[n].push(listed);
                let mut facings: Vec<Facing> = vec![];
                for facing in related().flat_map(|step| step.directions()).filter_map(Facing::new) {
                    if !facings.contains(&facing) {
                        facings.push(facing);
                    }
                    if !all.anywhere[n].contains(&facing) {
                        all.anywhere[n].push(facing);
                    }
                }
                all.at_site[n].push(facings);
            }
        }
        // Java orders them by their number within each family, so the families mix.
        for list in &mut all.anywhere {
            *list = by_number(std::mem::take(list), |facing| facing.index());
        }
        Ok(all)
    }
}
