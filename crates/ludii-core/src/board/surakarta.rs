//! The two tracks that each loop of a Surakarta board makes, one each way round.

use super::areas::Line;
use super::kinds::Basis;
use super::topology::Topology;
use super::track::Track;
use super::value::optional_size;
use super::work::{MAX_ELEMENTS, Work, invalid, too_large};
use crate::error::Error;
use crate::language::Call;
use crate::site::SiteType;

pub(super) fn tracks(
    call: &Call,
    topology: &Topology,
    basis: Option<Basis>,
    work: Work,
) -> Result<Vec<Track>, Error> {
    let basis =
        basis.ok_or_else(|| invalid("A Surakarta board needs a square or triangular tiling"))?;
    let count = |line| topology.lines(SiteType::Vertex, line).len() as i32 - 1;
    let (rows, columns) = (count(Line::Rows), count(Line::Columns));
    let from = optional_size(call, "from", work)?.unwrap_or(1);
    let loops = match (optional_size(call, "loops", work)?, basis) {
        (Some(loops), _) => loops,
        (None, Basis::Square) => (rows.min(columns) - 1) / 2,
        (None, Basis::Triangular) => rows / 2,
        _ => return Ok(vec![]),
    };
    let mut tracks = vec![];
    for number in from..from.saturating_add(loops.max(0)) {
        let ring = match basis {
            Basis::Square => square(rows + 1, columns + 1, number, work)?,
            Basis::Triangular => triangle(rows + 1, number, work)?,
            _ => break,
        };
        for (way, letter) in [(false, 'F'), (true, 'B')] {
            let mut ring = ring.clone();
            if way {
                ring.reverse();
            }
            let mut sites = vec![];
            for (n, &(site, corner)) in ring.iter().enumerate() {
                sites.push(site);
                if corner && ring[(n + 1) % ring.len()].1 {
                    sites.push(site);
                }
            }
            let name = format!("Track{number}{letter}");
            tracks.push(Track::new(name, 0, true, true, &sites, work)?);
            if tracks.len() > 200 {
                return Err(too_large("The board has too many loops"));
            }
        }
    }
    Ok(tracks)
}

/// The sites of one loop, each with whether it is a corner that slows pieces down.
type Ring = Vec<(i32, bool)>;

/// Adds a site. Java marks a corner by negating its number, which cannot mark site 0.
fn add(ring: &mut Ring, site: i32, corner: bool, work: Work) -> Result<(), Error> {
    work.charge(1)?;
    if ring.len() >= MAX_ELEMENTS {
        return Err(too_large("A loop has too many sites"));
    }
    let marked = if corner { site.wrapping_neg() } else { site };
    ring.push((marked.wrapping_abs(), marked < 0));
    Ok(())
}

fn square(rows: i32, columns: i32, number: i32, work: Work) -> Result<Ring, Error> {
    let mut ring = vec![];
    let product = |a: i32, b: i32| a.wrapping_mul(b);
    let ends = |i: i32, n: i32| i == 0 || i == n - 1;
    for column in 0..columns {
        let site = product(number, columns).wrapping_add(column);
        add(&mut ring, site, ends(column, columns), work)?;
    }
    for row in 0..rows {
        let site = (columns - 1).wrapping_sub(number).wrapping_add(product(row, columns));
        add(&mut ring, site, ends(row, rows), work)?;
    }
    let last = product(rows, columns).wrapping_sub(1);
    for column in 0..columns {
        let site = last.wrapping_sub(product(number, columns)).wrapping_sub(column);
        add(&mut ring, site, ends(column, columns), work)?;
    }
    for row in 0..rows {
        let start = product(rows, columns).wrapping_sub(columns).wrapping_add(number);
        add(&mut ring, start.wrapping_sub(product(row, columns)), ends(row, rows), work)?;
    }
    Ok(ring)
}

fn triangle(size: i32, number: i32, work: Work) -> Result<Ring, Error> {
    let mut ring = vec![];
    let (mut site, mut step) = (0_i32, size);
    for _ in 0..number.clamp(0, size) {
        site = site.wrapping_add(step);
        step -= 1;
    }
    let length = size.saturating_sub(number);
    let corner = |i: i32| i == 0 || i >= length - 1;
    for i in 0..length {
        add(&mut ring, site, corner(i), work)?;
        site = site.wrapping_add(1);
    }
    let (mut site, mut step) = (size.wrapping_sub(1).wrapping_sub(number), size - 1);
    for i in 0..length {
        add(&mut ring, site, corner(i), work)?;
        site = site.wrapping_add(step);
        step = step.wrapping_sub(1);
    }
    step = step.wrapping_add(3);
    for i in 0..length {
        add(&mut ring, site, corner(i), work)?;
        site = site.wrapping_sub(step);
        step = step.wrapping_add(1);
    }
    Ok(ring)
}
