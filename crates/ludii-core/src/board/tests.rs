use super::generate::{hexagon_of_hexes, rectangle, triangle_of_triangles};
use super::geometry::{Bounds, Point};
use super::polygon::Polygon;
use super::topology::{Element, Numbering, Topology};
use super::work::Work;
use super::{Area, Goal, Graph, Line, Relation, Shape, measure, property};
use crate::budget::{Budget, CancelFlag};
use crate::direction::Direction;
use crate::equipment::Equipment;
use crate::equipment::tests::equipment;
use crate::error::{Error, ErrorKind};
use crate::site::SiteType;

fn counts(graph: &Graph) -> [usize; 3] {
    SiteType::ALL.map(|kind| graph.count(kind))
}

fn square(side: i32, work: Work) -> Result<Graph, Error> {
    rectangle(side, side, Shape::Square, None, false, SiteType::Cell, work)
}

/// The sites of a board of three by three squares.
fn three_by_three() -> Result<Topology, Error> {
    let budget = Budget::unlimited();
    let work = Work::new(&budget);
    let graph = square(3, work)?;
    let measures = measure::measure(&graph, work)?;
    let numbering = Numbering { boardless: false, three_dimensions: false };
    Topology::build(&graph, measures, numbering, work)
}

/// The equipment of a game with the given board.
fn board(board: &str) -> Result<Equipment, Error> {
    equipment(&format!("(board {board} use:Vertex)"))
}

#[test]
fn answers_questions_about_neighbours_lines_and_areas() -> Result<(), Error> {
    let sites = three_by_three()?;
    let cell = SiteType::Cell;
    assert_eq!(sites.neighbours(cell, 4, Relation::Orthogonal), [7, 5, 1, 3]);
    assert_eq!(sites.neighbours(cell, 0, Relation::Diagonal), [4]);
    assert_eq!(sites.step(cell, 0, cell, Direction::N).collect::<Vec<_>>(), [3]);
    let east: Vec<&[i32]> = sites.radials(cell, 0, Direction::E).map(|r| r.sites()).collect();
    assert_eq!(east, [[0, 1, 2]]);
    assert_eq!(sites.area(cell, Area::Corners), [0, 2, 6, 8]);
    assert_eq!(sites.lines(cell, Line::Rows).get(1), [3, 4, 5]);
    assert_eq!(sites.site_called(cell, "B2"), Some(4));
    Ok(())
}

#[test]
fn counts_the_steps_between_sites() -> Result<(), Error> {
    let sites = three_by_three()?;
    let budget = Budget::unlimited();
    let cell = SiteType::Cell;
    let relation = Relation::Orthogonal;
    assert_eq!(sites.distances(cell, 0, relation, &budget), [0, 1, 2, 1, 2, 3, 2, 3, 4]);
    assert_eq!(sites.furthest(cell, 0, relation, &budget), 4);
    assert_eq!(sites.distances_to(cell, Goal::Centre)[0], 1);
    Ok(())
}

#[test]
fn gives_nothing_for_sites_off_the_board() -> Result<(), Error> {
    let sites = three_by_three()?;
    let budget = Budget::unlimited();
    for site in [-1, 9, i32::MIN, i32::MAX] {
        let cell = SiteType::Cell;
        assert!(sites.element(cell, site).is_none());
        assert!(sites.neighbours(cell, site, Relation::All).is_empty());
        assert!(sites.directions_at(cell, site, Relation::All).is_empty());
        assert!(sites.steps(cell, site).is_empty());
        assert_eq!(sites.all_radials(cell, site).len(), 0);
        assert_eq!(sites.radials(cell, site, Direction::N).len(), 0);
        assert!(sites.distances(cell, site, Relation::All, &budget).is_empty());
        assert_eq!(sites.furthest(cell, site, Relation::All, &budget), 0);
    }
    Ok(())
}

#[test]
fn builds_the_three_regular_tilings() -> Result<(), Error> {
    let budget = Budget::unlimited();
    let work = Work::new(&budget);
    assert_eq!(counts(&square(3, work)?), [16, 24, 9]);
    assert_eq!(counts(&hexagon_of_hexes(2, work)?), [24, 30, 7]);
    let triangles = triangle_of_triangles(2, SiteType::Vertex, work)?;
    assert_eq!(counts(&triangles), [3, 3, 1]);
    Ok(())
}

#[test]
fn numbers_and_labels_sites_from_the_bottom_left() -> Result<(), Error> {
    let budget = Budget::unlimited();
    let work = Work::new(&budget);
    let graph = square(3, work)?;
    let measures = measure::measure(&graph, work)?;
    let numbering = Numbering { boardless: false, three_dimensions: false };
    let sites = Topology::build(&graph, measures, numbering, work)?;
    let labels: Vec<&str> = sites.cells.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["A1", "B1", "C1", "A2", "B2", "C2", "A3", "B3", "C3"]);
    assert_ne!(sites.cells[4].properties & property::CENTRE, 0);
    assert_ne!(sites.cells[0].properties & property::CORNER, 0);
    let phases: Vec<u32> = sites.cells.iter().map(|c| c.phase).collect();
    assert_eq!(phases, [0, 1, 0, 1, 0, 1, 0, 1, 0]);
    Ok(())
}

#[test]
fn removing_a_vertex_takes_its_edges_and_cells() -> Result<(), Error> {
    let budget = Budget::unlimited();
    let work = Work::new(&budget);
    let mut graph = square(2, work)?;
    graph.remove_vertex(4, work)?;
    assert_eq!(counts(&graph), [8, 8, 0]);
    Ok(())
}

#[test]
fn stops_at_the_budget_and_at_the_size_limit() {
    let small = Budget::new(10, CancelFlag::new());
    let stopped = square(20, Work::new(&small)).map(|_| ());
    assert_eq!(stopped.map_err(|e| e.kind().clone()), Err(ErrorKind::TooMuchWork));
    let budget = Budget::unlimited();
    let huge = square(1000, Work::new(&budget)).map(|_| ());
    assert_eq!(huge.map_err(|e| e.kind().clone()), Err(ErrorKind::TooLarge));
}

/// The vertices that each vertex steps to in a direction.
fn steps(made: &Equipment, direction: Direction) -> Vec<Vec<i32>> {
    let (sites, vertex) = (&made.board.topology, SiteType::Vertex);
    let from = 0..sites.vertices.len() as i32;
    from.map(|site| sites.step(vertex, site, vertex, direction).collect()).collect()
}

#[test]
fn a_removed_centre_still_gives_directions() -> Result<(), Error> {
    let made = board("(remove (concentric {1 4}) vertices:{0})")?;
    // The first vertex now has the number that the centre had.
    assert_eq!(steps(&made, Direction::Out), [vec![3, 1], vec![], vec![], vec![]]);
    assert_eq!(steps(&made, Direction::CW), [vec![], vec![0], vec![1], vec![2]]);
    let is_pivot = |vertex: &Element| vertex.properties & property::PIVOT != 0;
    assert!(!made.board.topology.vertices.iter().any(is_pivot));
    // Java fails if no vertex has that number any more.
    assert!(board("(remove (renumber (concentric {1 6})) vertices:{5 5 4 3})").is_err());
    Ok(())
}

#[test]
fn a_new_crossing_turns_around_the_first_centre() -> Result<(), Error> {
    let circles = "(merge (concentric {1 4}) (shift 9 0 (concentric {1 4})))";
    let lines = "edges:{{{3 1} {3 -1}} {{0 0} {9 0}}}";
    let made = board(&format!("(splitCrossings (add {circles} {lines}))"))?;
    assert_eq!(steps(&made, Direction::In)[12], [3]);
    assert_eq!(steps(&made, Direction::Out)[12], [6]);
    Ok(())
}

#[test]
fn numbers_heights_that_share_a_label_as_java_does() -> Result<(), Error> {
    let points = "vertices:{{0 0 .2} {0 0 0} {0 0 .1} {9 0 .1}}";
    let made = board(&format!("(graph {points} edges:{{}})"))?;
    let layers = made.board.topology.lines(SiteType::Vertex, Line::Layers);
    assert_eq!(layers.iter().collect::<Vec<_>>(), [&[0][..], &[2, 3], &[1]]);
    // Java fails if it looks for a height that its list, now out of order, seems to lack.
    assert!(board("(graph vertices:{{0 0 .2} {0 0 0} {0 0 .1} {9 0 .2}} edges:{})").is_err());
    Ok(())
}

#[test]
fn a_polygon_is_copied_once_for_each_turn_but_the_first() -> Result<(), Error> {
    let budget = Budget::unlimited();
    let corners = vec![Point::flat(2.0, 0.0), Point::flat(3.0, 0.0)];
    let count = |turns: i32| -> Result<usize, Error> {
        Ok(Polygon::turned(corners.clone(), turns, Work::new(&budget))?.len())
    };
    assert_eq!([count(0)?, count(1)?, count(4)?, count(-3)?], [2, 2, 8, 6]);
    Ok(())
}

#[test]
fn an_edge_is_not_split_by_a_vertex_above_it() -> Result<(), Error> {
    let vertices = "vertices:{{0 0 0} {0 1 0} {0 .5 .25} {0 .5 .5} {0 .5 0}}";
    let made = board(&format!("(splitCrossings (graph {vertices} edges:{{{{0 1}}}}))"))?;
    let edges = &made.board.topology.edges;
    assert_eq!(edges.iter().map(|e| &e.vertices[..]).collect::<Vec<_>>(), [[0, 4], [4, 1]]);
    Ok(())
}

#[test]
fn a_cell_without_all_its_edges_is_refused() -> Result<(), Error> {
    let square = "vertices:{{0 0} {0 1} {1 1} {1 0}} edges:{{0 1} {1 2} {2 3}}";
    let cells = |cells: &str| board(&format!("(add (graph {square}) cells:{{{cells}}})"));
    // Java leaves out a cell whose first edge is missing.
    assert_eq!(cells("{3 0 1 2}")?.board.topology.cells.len(), 0);
    assert!(cells("{0 1 2 3}").is_err());
    Ok(())
}

#[test]
fn a_celtic_board_needs_a_cell() {
    assert!(board("(celtic 1)").is_ok());
    assert!(board("(celtic 0)").is_err());
    assert!(board("(merge (celtic 3 -1) (square 3))").is_err());
}

#[test]
fn the_box_around_points_keeps_the_first_zero() {
    let around = |x: [f64; 2]| Bounds::of(x.into_iter().map(|x| Point::flat(x, 1.0)));
    assert!(around([-0.0, 0.0]).min_x.is_sign_negative());
    assert!(around([0.0, -0.0]).min_x.is_sign_positive());
    assert!(around([-0.0, 0.0]).max_x.is_sign_negative());
}

#[test]
fn a_hole_cannot_remove_more_than_it_covers() {
    let hole = "(poly {{0.29 0.7} {2.3 0.85} {2.69 -1.1} {1.50 -0.4}} rotns:-3)";
    assert!(board(&format!("(hole (celtic 1) {hole})")).is_err());
    assert!(board(&format!("(hole (square 3) {hole})")).is_ok());
}

#[test]
fn a_surakarta_board_needs_a_tiling_with_loops() -> Result<(), Error> {
    let tracks = |graph: &str| -> Result<usize, Error> {
        Ok(equipment(&format!("(surakartaBoard {graph})"))?.board.tracks.len())
    };
    assert_eq!([tracks("(square 6)")?, tracks("(tri Star 1)")?], [4, 4]);
    // The graph has no tiling, but Java only fails if it does not say so.
    assert_eq!(tracks("(merge (square 3) (square 3))")?, 0);
    assert!(tracks("(hex 3)").is_err());
    Ok(())
}
