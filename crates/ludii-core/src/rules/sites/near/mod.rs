//! Sites around others, or in line with them.

mod around;
mod distance;
mod lines;
mod touching;

use around::Around;
use distance::{Distance, Expand};
use lines::Lines;
use touching::Touching;

use crate::language::{Arg, Call};
use crate::region::Region;
use crate::rules::{Builder, Context, Int, Result, Sites};

/// Sites found by looking around from others.
#[derive(Clone, Debug)]
pub enum Near {
    /// At some distance in a straight line.
    Around(Box<Around>),
    /// Along straight lines.
    Lines(Box<Lines>),
    /// So many steps away.
    Distance(Box<Distance>),
    /// A set together with its neighbours.
    Expand(Box<Expand>),
    /// Sites that touch something, or that something once stood on.
    Touching(Box<Touching>),
}

impl Near {
    /// Whether a site is one of them.
    pub(super) fn contains(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Lines(lines) => lines.contains(site, ctx),
            _ => self.eval(ctx).contains(site),
        }
    }

    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        match self {
            Self::Around(around) => around.eval(ctx),
            Self::Lines(lines) => lines.eval(ctx),
            Self::Distance(distance) => distance.eval(ctx),
            Self::Expand(expand) => expand.eval(ctx),
            Self::Touching(touching) => touching.eval(ctx),
        }
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Near>> {
    Ok(Some(match (call.path(), call.word()) {
        ("functions.region.math.Expand", _) => Near::Expand(distance::expand(call, b)?.into()),
        ("functions.region.sites.Sites", "Around") => Near::Around(around::build(call, b)?.into()),
        ("functions.region.sites.Sites", "Distance") => {
            Near::Distance(distance::build(call, b)?.into())
        }
        ("functions.region.sites.Sites", _) => {
            if let Some(lines) = lines::build(call, b)? {
                Near::Lines(lines.into())
            } else if let Some(touching) = touching::build(call, b)? {
                Near::Touching(touching.into())
            } else {
                return Ok(None);
            }
        }
        _ => return Ok(None),
    }))
}

/// Where rules look from: one site, or each site of a set.
#[derive(Clone, Debug)]
pub enum Origins {
    Site(Int),
    Sites(Sites),
}

impl Origins {
    /// Reads the argument called `name`, whichever of the two it is.
    fn build(call: &Call, name: &str, b: &Builder<'_>) -> Result<Self> {
        let mut given = call.constructor.parameters.iter().zip(&call.args);
        let is_set = given.any(|(parameter, arg)| {
            parameter.name == name
                && *arg != Arg::Missing
                && parameter.class.ends_with("RegionFunction")
        });
        let args = b.args(call);
        Ok(if is_set { Self::Sites(args.get(name)?) } else { Self::Site(args.get(name)?) })
    }

    /// The sites. A negative number stands for none.
    fn eval(&self, ctx: &mut Context<'_>) -> Region {
        match self {
            Self::Site(site) => Region::from_iter([site.eval(ctx)]),
            Self::Sites(sites) => sites.eval(ctx),
        }
    }
}
