//! Phases, which colour a board so that neighbours differ, and the slant of edges.

use std::collections::VecDeque;

use super::{PerElement, discrete_direction, property};
use crate::board::graph::Graph;
use crate::board::work::Work;
use crate::error::Error;
use crate::maths;
use crate::site::SiteType;

pub(super) fn measure(
    graph: &Graph,
    properties: &mut PerElement<u64>,
    work: Work,
) -> Result<(), Error> {
    for kind in SiteType::ALL {
        phases(graph, kind, &mut properties[kind.index()], work)?;
    }
    for (edge, bits) in graph.edges.iter().zip(&mut properties[SiteType::Edge.index()]) {
        work.charge(1)?;
        let [a, b] = edge.ends.map(|v| graph.vertices[v].at);
        let direction = discrete_direction(maths::atan2(b.y - a.y, b.x - a.x), 16);
        *bits |= match direction {
            0 | 8 => property::AXIAL | property::HORIZONTAL,
            4 | 12 => property::AXIAL | property::VERTICAL,
            1..=3 | 9..=11 => property::ANGLED | property::SLASH,
            _ => property::ANGLED | property::SLOSH,
        };
    }
    Ok(())
}

/// Calls `visit` with each neighbour of an element, in Java's order.
fn neighbours(graph: &Graph, kind: SiteType, id: usize, mut visit: impl FnMut(usize)) {
    match kind {
        SiteType::Vertex => {
            graph.vertices[id].edges.iter().for_each(|&e| visit(graph.edges[e].other(id)));
        }
        SiteType::Edge => {
            for end in graph.edges[id].ends {
                graph.vertices[end].edges.iter().filter(|&&e| e != id).for_each(|&e| visit(e));
            }
        }
        SiteType::Cell => {
            let edges = graph.faces[id].edges.iter();
            edges.filter_map(|&e| graph.edges[e].other_face(id)).for_each(visit);
        }
    }
}

/// The phases of an element's neighbours, taking the lowest phase of each.
fn taken(graph: &Graph, kind: SiteType, id: usize, phases: &[u64]) -> (u64, usize) {
    let mut used = 0_u64;
    let mut looked = 1;
    neighbours(graph, kind, id, |n| {
        looked += 1;
        used |= phases[n] & phases[n].wrapping_neg();
    });
    (used, looked)
}

fn phases(graph: &Graph, kind: SiteType, properties: &mut [u64], work: Work) -> Result<(), Error> {
    let count = graph.count(kind);
    // One bit for each phase. An element that neighbours itself can end up with two.
    let mut phases = vec![0_u64; count];
    let mut visited = vec![false; count];
    let mut queue = VecDeque::new();
    for start in 0..count {
        if phases[start] != 0 {
            continue;
        }
        phases[start] = 1;
        queue.push_back(start);
        while let Some(id) = queue.pop_front() {
            work.charge(1)?;
            if visited[id] {
                continue;
            }
            let (used, looked) = taken(graph, kind, id, &phases);
            work.charge(looked)?;
            phases[id] |= 1 << used.trailing_ones().min(4);
            visited[id] = true;
            let mut next = vec![];
            neighbours(graph, kind, id, |n| next.push(n));
            for n in next {
                if visited[n] {
                    continue;
                }
                let (used, looked) = taken(graph, kind, n, &phases);
                work.charge(looked)?;
                if used.count_ones() > 1 {
                    queue.push_front(n);
                } else {
                    queue.push_back(n);
                }
            }
        }
    }
    for (bits, phases) in properties.iter_mut().zip(phases) {
        *bits |= phases * property::PHASE_0;
    }
    Ok(())
}
