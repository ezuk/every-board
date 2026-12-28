//! Finding things among the equipment.

use super::{Component, ComponentKind, Container, Equipment};
use crate::board::{Element, property};
use crate::region::Region;
use crate::site::SiteType;

impl Component {
    /// The numbers on its faces, if it is a die.
    pub fn faces(&self) -> &[i32] {
        match &self.kind {
            ComponentKind::Die { faces, .. } => faces,
            _ => &[],
        }
    }

    /// Whether this is its name without the number of its owner.
    pub fn is_called(&self, name: &str) -> bool {
        self.short_name.as_deref() == Some(name)
    }

    /// Whether it is a die.
    pub fn is_die(&self) -> bool {
        matches!(self.kind, ComponentKind::Die { .. })
    }
}

impl Equipment {
    /// The component with this number. There is none for 0, which stands for nothing.
    pub fn component(&self, number: i32) -> Option<&Component> {
        self.components.get(usize::try_from(number).ok()?).filter(|_| number > 0)
    }

    /// The components for which a test holds, in order.
    pub fn components_where(&self, test: impl Fn(&Component) -> bool) -> Vec<i32> {
        let components = self.components.iter().zip(0..).skip(1);
        components.filter(|(component, _)| test(component)).map(|(_, index)| index).collect()
    }

    /// The container with exactly this name, and its number.
    pub fn container_named(&self, name: &str) -> Option<(usize, &Container)> {
        self.containers.iter().enumerate().find(|(_, container)| container.name == name)
    }

    /// The number of the container or component with exactly this name. Containers come first.
    pub fn index_of(&self, name: &str) -> Option<i32> {
        let container = self.container_named(name).map(|(index, _)| index as i32);
        container.or_else(|| self.components_where(|c| c.name == name).first().copied())
    }

    /// The kind of site that rules mean when they do not say.
    pub fn default_site(&self) -> SiteType {
        self.board.default_site
    }

    /// The sites of one kind on the board.
    pub fn sites(&self, kind: SiteType) -> &[Element] {
        self.board.topology.elements(kind)
    }

    /// The board sites for which a test holds.
    pub fn sites_where(&self, kind: SiteType, test: impl Fn(&Element) -> bool) -> Region {
        let sites = self.sites(kind).iter().zip(0..);
        sites.filter(|(site, _)| test(site)).map(|(_, number)| number).collect()
    }

    /// The site with this coordinate, such as `A1`. Edges have none.
    pub fn site_called(&self, kind: SiteType, coordinate: &str) -> Option<i32> {
        self.board.topology.site_called(kind, coordinate)
    }

    /// The board site that a word such as `LeftSite` stands for.
    pub fn landmark(&self, word: &str) -> Option<i32> {
        let kind = match self.default_site() {
            SiteType::Vertex => SiteType::Vertex,
            _ => SiteType::Cell,
        };
        let first = |flag| self.sites_where(kind, |site| site.properties & flag != 0).iter().next();
        match word {
            "BottomSite" => first(property::BOTTOM),
            "CentreSite" => first(property::CENTRE),
            "LeftSite" => first(property::LEFT),
            "RightSite" => first(property::RIGHT),
            "Topsite" => first(property::TOP),
            "FirstSite" => Some(0),
            "LastSite" => Some(self.sites(kind).len() as i32 - 1),
            _ => None,
        }
    }
}
