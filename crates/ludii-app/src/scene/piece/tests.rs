use std::sync::Arc;

use ludii_core::budget::Budget;
use ludii_core::text::{Library, Selection, Source};

use super::face::Paint;
use super::*;
use crate::chance::Dice;
use crate::load::{Loaded, Origin, load};
use crate::scene::look::Colours;
use crate::scene::shape::{Ink, Step, join};
use crate::scene::{Panel, Scene, Spot, Use};

/// A game on a square board with these pieces, looking as `graphics` says.
fn game(equipment: &str, graphics: &str) -> Arc<Loaded> {
    let text = format!(
        r#"(game "Test" (players 2) (equipment {{ (board (square 3)) {equipment} }})
            (rules (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win)))))
           (metadata (graphics {{ {graphics} }}))"#
    );
    let source = Source { name: "Test.lud", text: &text };
    let origin = Origin::Pack("Test".into());
    let map = Dice::new([0; 32]);
    let budget = Budget::unlimited();
    let loaded = load(origin, source, Selection::default(), &Library::new(), map, &budget);
    Arc::new(loaded.unwrap_or_else(|e| panic!("{e}")))
}

/// Every kind of piece of a game, by the name of its component.
fn pictures(equipment: &str, graphics: &str) -> BTreeMap<String, Specimen> {
    let loaded = game(equipment, graphics);
    let rules = loaded.game.games().next().expect("a game");
    let specimens = specimens_of(rules, &loaded.looks[0]);
    let name = |number: usize| rules.equipment.components[number].name.clone();
    specimens.into_iter().map(|specimen| (name(specimen.component), specimen)).collect()
}

fn fills(specimen: &Specimen) -> Vec<Colour> {
    let fill = |shape: &Shape| match shape {
        Shape::Path { fill: Some(Ink::Colour(colour)), .. } => Some(*colour),
        _ => None,
    };
    specimen.shapes.iter().filter_map(fill).collect()
}

fn texts(specimen: &Specimen) -> Vec<&str> {
    let shapes = specimen.shapes.iter();
    shapes
        .filter_map(|shape| match shape {
            Shape::Text { text, .. } => Some(text.as_str()),
            Shape::Path { .. } => None,
        })
        .collect()
}

#[test]
fn a_piece_without_a_picture_is_written_out() {
    let pieces = pictures(r#"(piece "Zyx" Each)"#, "");
    assert!(!pieces["Zyx1"].pictured);
    assert_eq!(texts(&pieces["Zyx1"]), ["Zyx"]);
    assert_ne!(fills(&pieces["Zyx1"]), fills(&pieces["Zyx2"]));
}

#[test]
fn a_named_edge_colours_the_lines_of_a_pale_piece() {
    let green = Colour::hex(0x008000);
    let pale = Paint::of(palette::IVORY, Colours { edge: Some(green), ..Colours::default() });
    assert_eq!(pale.lines.0, green);
    let black = Colours { edge: Some(palette::EDGE), ..Colours::default() };
    assert_eq!(Paint::of(palette::IVORY, black).lines.0, palette::IVORY);
    assert_eq!(Paint::of(palette::NOBODY, Colours::default()).lines.0, palette::NOBODY);
}

#[test]
fn dice_with_the_same_lines_for_different_numbers_have_them_written() {
    let dice = r#"(dice d:2 facesByDie:{{0 15} {0 20}} num:2)"#;
    let graphics = r#"(piece Style "Die" NativeAmericanDice) (piece Rename piece:"Die1" "Patol2")
        (piece Rename piece:"Die2" "Patol2")"#;
    let pieces = pictures(dice, graphics);
    // Both have no lines for 0, and the same lines for something else.
    assert_eq!(texts(&pieces["Die1"]), ["15"]);
    assert_eq!(texts(&pieces["Die2"]), ["20"]);
    let alike = pictures(&dice.replace("20", "15"), graphics);
    assert!(texts(&alike["Die1"]).is_empty());
}

#[test]
fn a_tile_is_turned_as_the_author_says() {
    let tile = r#"(tile "Lion" Each)"#;
    let art = r#"(piece Foreground "Lion" image:"Giraffe" scale:0.9)"#;
    let upright = pictures(tile, art);
    let turned = pictures(tile, &format!("{art} (piece Rotate P2 degrees:180)"));
    assert_eq!(upright["Lion1"].shapes, turned["Lion1"].shapes);
    assert_ne!(upright["Lion2"].shapes, turned["Lion2"].shapes);
}

#[test]
fn a_piece_in_the_style_of_a_tile_shows_only_what_the_author_puts_on_it() {
    let art = r#"(piece Foreground image:"Counter" scale:0.8)"#;
    let shapes = |name: &str, art: &str| {
        let pieces = pictures(&format!(r#"(piece "{name}" Each)"#), art);
        pieces[format!("{name}1").as_str()].shapes.clone()
    };
    let tile = format!("(piece Style Tile) {art}");
    assert_eq!(shapes("Lion", &tile), shapes("Zyx", &tile));
    assert_ne!(shapes("Lion", art), shapes("Lion", &tile));
    // With nothing on it, the name is all there is to know it by.
    assert_ne!(shapes("Lion", "(piece Style Tile)"), []);
}

#[test]
fn a_larger_picture_of_the_author_replaces_a_written_name() {
    let has_name = |scale: f32| {
        let art = format!(r#"(piece Scale {scale}) (piece Foreground image:"Triangle" scale:0.6)"#);
        let pieces = pictures(r#"(piece "Zyx" Each)"#, &art);
        pieces["Zyx1"].shapes.iter().any(|shape| matches!(shape, Shape::Text { .. }))
    };
    assert!(has_name(1.0), "a mark on a piece leaves its name");
    assert!(!has_name(0.1), "a name that cannot be read says nothing");
}

#[test]
fn what_the_author_adds_does_not_turn_with_the_piece() {
    let art = r#"(piece Background "Zyx" image:"Triangle" rotation:90) (piece Rename piece:"Zyx" "Pawn")"#;
    let upright = pictures(r#"(piece "Zyx" Each)"#, art);
    let turned = pictures(r#"(piece "Zyx" Each)"#, &format!("{art} (piece Rotate degrees:180)"));
    let (upright, turned) = (&upright["Zyx1"].shapes, &turned["Zyx1"].shapes);
    assert_eq!(upright[0], turned[0]);
    assert_ne!(upright.last(), turned.last());
}

#[test]
fn text_that_the_author_adds_stands_out_from_a_piece_of_any_colour() {
    let art = r#"(piece Foreground text:"7" scale:0.5) (player Colour P1 (colour Black))"#;
    let pieces = pictures(r#"(piece "Pawn" Each)"#, art);
    for name in ["Pawn1", "Pawn2"] {
        let text = pieces[name].shapes.iter().find(|shape| matches!(shape, Shape::Text { .. }));
        let Some(Shape::Text { ink: Ink::Colour(ink), rim, .. }) = text else {
            panic!("{name} has no text")
        };
        assert_eq!((*ink, *rim), (palette::EDGE, Some(ink.contrast().into())));
    }
}

#[test]
fn characters_read_from_top_to_bottom_whichever_way_a_piece_points() {
    let graphics = r#"(piece Style "Pawn" ExtendedShogi) (piece Rename piece:"Pawn" "GoldGeneral")
        (piece Rotate P2 degrees:180)"#;
    let pieces = pictures(r#"(piece "Pawn" Each)"#, graphics);
    let column = |name: &str| {
        let texts = pieces[name].shapes.iter().filter_map(|shape| match shape {
            Shape::Text { text, at, .. } => Some((text.clone(), at.y)),
            Shape::Path { .. } => None,
        });
        texts.collect::<Vec<_>>()
    };
    let (first, second) = (column("Pawn1"), column("Pawn2"));
    assert_eq!(first.len(), 2);
    assert!(second[0].1 < second[1].1);
    assert_eq!([&first[0].0, &first[1].0], [&second[0].0, &second[1].0]);
}

#[test]
fn a_piece_whose_owner_is_secret_asks_for_nobody() {
    let loaded = game(r#"(piece "Pawn" Each)"#, "");
    let rules = loaded.game.games().next().expect("a game");
    let board = Frame::board(&rules.equipment.board, &loaded.looks[0]);
    let site =
        Site { kind: SiteType::Cell, site: 0, container: 0, frame: &board, at: pos(0.0, 0.0) };
    let known = Seen { what: Some(2), who: Some(2), state: None, value: None, rotation: None };
    let pawn = rules.equipment.components.get(2);
    let asked = |piece| {
        let subject = site.subject(pawn, piece);
        (subject.owner, subject.name.to_owned())
    };
    assert_eq!(asked(known), (2, "Pawn2".to_owned()));
    assert_eq!(asked(Seen { who: None, ..known }), (0, "Pawn".to_owned()));
}

#[test]
fn a_tile_has_the_edge_that_the_author_names() {
    let edge = |graphics: &str| {
        let tile = pictures(r#"(tile "Lion" Each)"#, graphics).remove("Lion1").expect("a tile");
        tile.shapes.iter().find_map(|shape| match shape {
            Shape::Path { stroke: Some(stroke), .. } => Some(stroke.ink),
            _ => None,
        })
    };
    let red = r#"(piece Colour "Lion" strokeColour:(colour Red))"#;
    assert_eq!(edge(red), Some(Colour::hex(0xFF0000).into()));
    assert_eq!(edge(""), Some(palette::EDGE.into()));
}

#[test]
fn only_dark_pieces_have_light_details() {
    let edge = |rgb| Paint::of(Colour::hex(rgb), Colours::default()).edge;
    assert_eq!(edge(0x000000), palette::PALE);
    assert_eq!(edge(0xFF0000), palette::EDGE);
}

#[test]
fn a_piece_without_an_outline_gets_one_only_where_it_would_be_lost() {
    let paint = Paint::of(palette::IVORY, Colours::default());
    let bare = Paint { edge: Colour { alpha: 0, ..palette::EDGE }, ..paint };
    assert!(bare.on(palette::IVORY).edge.alpha > 0);
    assert_eq!(bare.on(palette::EDGE).edge.alpha, 0);
}

#[test]
fn the_ground_is_what_most_sites_show() {
    let sites = [pos(1.0, 1.0), pos(3.0, 1.0), pos(9.0, 9.0)];
    let under = |backdrop: &[Shape], sites: &[Pos], size| ground(colours_at(backdrop, sites, size));
    assert_eq!(under(&[], &sites, 1.0), palette::PAPER);
    let square = |at: f32, size: f32, rgb: u32| {
        Shape::filled(Path::rectangle(pos(at, at), size, size), Colour::hex(rgb))
    };
    let (mat, board, dot) = (0xFFFFFF, 0x123456, 0x654321);
    let backdrop = [square(0.0, 10.0, mat), square(0.0, 5.0, board), square(0.9, 0.2, dot)];
    assert_eq!(under(&backdrop, &sites, 1.0), Colour::hex(board));
    assert_eq!(under(&backdrop, &sites[2..], 1.0), Colour::hex(mat));
}

#[test]
fn die_faces_show_dots_numbers_or_nothing() {
    let six = dice::face("square", Some(6), false, palette::EDGE);
    assert!(matches!(six.as_slice(), [Shape::Path { .. }]));
    assert!(dice::face("square", Some(0), false, palette::EDGE).is_empty());
    let twelve = dice::face("square", Some(12), false, palette::EDGE);
    assert!(matches!(twelve.as_slice(), [Shape::Text { text, .. }] if text == "12"));
    for shape in ["square", "triangle", "hexagon"] {
        let [Shape::Text { size, .. }] =
            dice::face(shape, Some(-1_234_567), true, palette::EDGE)[..]
        else {
            panic!("a number on a {shape}")
        };
        assert!(size > 0.08 && size * 0.55 * 8.0 < 0.81, "{shape}: {size}");
    }
    let unseen = dice::face("square", None, false, palette::EDGE);
    assert!(matches!(unseen.as_slice(), [Shape::Text { text, .. }] if text == "?"));
}

/// The scene of a game as it starts.
fn whole(text: &str) -> Scene {
    let source = Source { name: "Test.lud", text };
    let budget = Budget::unlimited();
    let origin = Origin::Pack("Test".into());
    let map = Dice::new([0; 32]);
    let loaded = load(origin, source, Selection::default(), &Library::new(), map, &budget);
    let loaded = Arc::new(loaded.unwrap_or_else(|e| panic!("{e}")));
    let dice = Dice::new([0; 32]);
    let mut session = crate::session::Session::new(loaded, vec![], dice, &budget).unwrap();
    session.look();
    session.view().scene
}

/// The board of a game as it starts.
fn opening(text: &str) -> (Panel, Vec<Drawing>) {
    let scene = whole(text);
    (scene.panels[0].clone(), scene.drawings)
}

#[test]
fn a_value_of_a_puzzle_has_the_picture_that_its_author_names() {
    let (board, drawings) = opening(
        r#"(game "Mines" (players 1) (equipment {(board (square 2) (values Cell (range 0 3)))})
            (rules (start (set Cell {{0 0} {1 1} {2 2}})) (play (satisfy (all Different (sites Board))))
                (end (if (is Solved) (result P1 Win)))))
            (metadata (graphics {(piece Rename piece:"0" "disc4") (piece Rename piece:"1" "Bomb")}))"#,
    );
    let shapes = |site: i32| {
        let spot = board.spots.iter().find(|spot| spot.place.site == site).unwrap();
        let piece = board.pieces.iter().find(|piece| piece.at == spot.at).unwrap();
        &drawings.iter().find(|drawing| drawing.name == piece.drawing).unwrap().shapes
    };
    let written = |site: i32| shapes(site).iter().any(|shape| matches!(shape, Shape::Text { .. }));
    assert_eq!([0, 1, 2].map(written), [false, false, true]);
    assert_ne!(shapes(0), shapes(1));
    // The last site can be filled. That goes without saying.
    assert!(board.spots.iter().any(|spot| spot.place.site == 3 && spot.usable == Use::Open));
    assert!(board.over.is_empty());
}

#[test]
fn a_long_line_stays_on_the_rim_of_its_board() {
    let (board, _) = opening(
        r#"(game "Rim" (players 1) (equipment {(board (graph vertices:{{0 0} {5 0} {10 0} {5 5}}
            edges:{{0 1} {1 2} {0 2} {0 3} {2 3}}) use:Edge)}) (rules (start (set P1 Edge (sites Board Edge)))
            (play (move Remove (sites Occupied by:Mover on:Edge))) (end (if (no Moves Next) (result Mover Win)))))
            (metadata (graphics {(board Style PenAndPaper)}))"#,
    );
    let line = board.pieces.iter().find(|piece| piece.size > 99.0).unwrap();
    let parts: Vec<_> = board.pieces.iter().filter(|piece| piece.turn == 0.0).collect();
    assert_eq!(parts.len(), 3);
    assert!(parts.iter().all(|part| (part.at.y - line.at.y).abs() < 0.01), "{parts:?}");
}

/// A game with the same stack in the middle of its board and in a hand.
fn piled(items: &str, graphics: &str) -> Scene {
    whole(&format!(
        r#"(game "Pile" (players 2)
        (equipment {{(board (square 3)) (hand Each) (piece "Disc" Each) (piece "Square" Each)
            (tile "Slab" Each numSides:4)}})
        (rules (start {{(place Stack items:{{{items}}} 4) (place Stack items:{{{items}}} (handSite P1))}})
            (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win)))))
        (metadata (graphics {{ {graphics} }}))"#
    ))
}

/// The pieces of the two stacks in such a game, their spots and the numbers written on them.
fn stacked(scene: &Scene) -> [(Vec<Sprite>, Spot, Vec<String>); 2] {
    [(0, 4), (1, 9)].map(|(panel, site)| {
        let panel = &scene.panels[panel];
        let pieces = panel.pieces.iter().filter(|piece| piece.place.site == site).cloned();
        let (numbers, pieces) = pieces.partition::<Vec<_>, _>(|p| p.drawing.starts_with("number"));
        let spot = panel.spots.iter().find(|spot| spot.place.site == site).unwrap().clone();
        (pieces, spot, numbers.into_iter().map(|number| number.drawing).collect())
    })
}

#[test]
fn a_tall_stack_has_a_number_and_each_level_its_owner() {
    let items = r#""Disc1" "Disc2" "Disc1" "Disc2" "Disc1" "Disc2" "Disc1""#;
    let [(discs, _, numbers), (hand, _, in_hand)] = stacked(&piled(items, ""));
    assert_eq!(discs.len(), 7);
    assert_eq!(numbers, ["number 7"]);
    assert_ne!(discs[0].drawing, discs[1].drawing);
    // Beside the board there is one of each kind.
    assert_eq!(hand.iter().map(|piece| piece.level).collect::<Vec<_>>(), [5, 6]);
    assert_eq!(in_hand, ["number 7"]);
}

#[test]
fn stacks_stay_on_their_site() {
    let on_board = [
        "Default",
        "Reverse",
        "DefaultAndCount",
        "Count",
        "None",
        "Ground",
        "GroundDynamic",
        "Fan",
        "FanAlternating",
        "Ring",
    ];
    let spreading = ["Backgammon", "TowardsCenter"];
    for shape in on_board.iter().chain(&spreading) {
        for height in [2, 3, 4, 5, 9, 25] {
            let items = r#""Disc1" "Square2" "Disc2" "#.repeat(9);
            let items: Vec<&str> = items.split_whitespace().take(height).collect();
            let scene = piled(&items.join(" "), &format!("(stackType {shape})"));
            let skipped = usize::from(spreading.contains(shape));
            for (pieces, spot, _) in stacked(&scene).iter().skip(skipped) {
                assert!(pieces.len() > 1, "{shape} {height}");
                for piece in pieces {
                    let drawing = scene.drawings.iter().find(|one| one.name == piece.drawing);
                    let bounds = drawing.unwrap().shapes.iter().filter_map(Shape::bounds);
                    let (low, high) = bounds.reduce(join).unwrap();
                    for (x, y) in [(low.x, low.y), (high.x, high.y)] {
                        let at = piece.at.moved(x * piece.size, y * piece.size);
                        let reach = (at.x - spot.at.x).abs().max((at.y - spot.at.y).abs());
                        assert!(reach < spot.reach * 1.01, "{shape} {height}: {reach} {piece:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_larger_piece_covers_a_smaller_one_as_on_a_table() {
    let sizes = r#"(stackType None) (piece Scale "Disc" 0.9) (piece Scale "Square" 0.4)"#;
    let [(pieces, spot, numbers), _] = stacked(&piled(r#""Square2" "Disc1""#, sizes));
    assert_eq!(pieces.iter().map(Sprite::is_covered).collect::<Vec<_>>(), [true, false]);
    assert!(pieces.iter().all(|piece| piece.at == spot.at));
    assert_eq!(numbers, ["number 2"]);
    assert!(spot.label.ends_with("top of a stack of 2"), "{}", spot.label);
    // The other way round both can be seen.
    let [(pieces, spot, numbers), _] = stacked(&piled(r#""Disc1" "Square2""#, sizes));
    assert!(!pieces.iter().any(Sprite::is_covered));
    assert!(numbers.is_empty());
    assert!(spot.label.ends_with("Below it: Player 1 disc"), "{}", spot.label);
}

#[test]
fn a_label_never_names_a_piece_that_lies_unseen() {
    let sizes = r#"(stackType None) (piece Scale "Disc" 0.9) (piece Scale "Square" 0.4)"#;
    let label = |items: &str| {
        let [(_, spot, numbers), (_, in_hand, _)] = stacked(&piled(items, sizes));
        assert_eq!(numbers, [format!("number {}", items.split(' ').count())]);
        let below = |label: &str| label.split("top of a stack of ").nth(1).unwrap().to_owned();
        assert_eq!(below(&spot.label), below(&in_hand.label));
        below(&spot.label)
    };
    // Only the highest of equal pieces is drawn, and speaks for the others.
    assert_eq!(label(r#""Square2" "Square2" "Disc1""#), "3");
    assert_eq!(label(r#""Square2" "Disc1" "Square2""#), "3. Below it: Player 1 disc");
    let below = "4. Below it: Player 2 square, Player 1 disc";
    assert_eq!(label(r#""Square2" "Disc1" "Square2" "Square1""#), below);
}

#[test]
fn pieces_of_one_size_never_hide_each_other() {
    let [(pieces, spot, _), _] =
        stacked(&piled(r#""Disc1" "Square2" "Disc2""#, "(stackType None)"));
    let apart = |a: &Sprite, b: &Sprite| a.at.distance(b.at) > spot.reach * 0.2;
    assert!(apart(&pieces[0], &pieces[1]) && apart(&pieces[1], &pieces[2]), "{pieces:?}");
    // A small one stays under a large one, wherever that goes.
    let small = r#"(stackType None) (piece Scale "Square" 0.4)"#;
    for items in [r#""Square2" "Disc1" "Disc2""#, r#""Disc1" "Square2" "Disc2""#] {
        let [(pieces, ..), _] = stacked(&piled(items, small));
        let (square, discs) = pieces.iter().partition::<Vec<_>, _>(|piece| piece.is_covered());
        assert!(apart(discs[0], discs[1]), "{pieces:?}");
        assert_eq!(square[0].at, discs[1].at);
    }
}

#[test]
fn nothing_says_that_there_are_more_pieces_than_a_player_may_know_of() {
    let secret = |level: usize| {
        let text = format!(
            r#"(game "Secret" (players 2) (equipment {{(board (square 3)) (piece "Disc" Each)}})
            (rules (start {{(place Stack items:{{"Disc2" "Disc1" "Disc1" "Disc2" "Disc1" "Disc2"}} 4)
                    (set Hidden at:4 level:{level} to:P1)}})
                (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win)))))"#
        );
        let scene = whole(&text);
        let board = &scene.panels[0];
        let spot = board.spots.iter().find(|spot| spot.place.site == 4).unwrap();
        (board.pieces.iter().map(|piece| piece.level).collect::<Vec<_>>(), spot.label.clone())
    };
    let (levels, label) = secret(0);
    assert_eq!(levels, [1, 2, 3, 4, 5]);
    let below = "Player 2 disc on B2, top of a stack of 5. Below it: Player 1 disc, Player 2 disc, \
        Player 1 disc twice";
    assert_eq!(label, below);
    // The highest piece that is known of stands for the site.
    let (levels, label) = secret(5);
    assert_eq!(levels, [0, 1, 2, 3, 4]);
    assert!(label.starts_with("Player 1 disc on B2, top of a stack of 5"), "{label}");
}

#[test]
fn stacks_on_neighbouring_cells_of_any_form_do_not_cover_each_other() {
    for board in ["(square 3)", "(hex 3)", "(tri 4)"] {
        for shape in ["Ground", "Ring", "Fan"] {
            let (board, _) = opening(&format!(
                r#"(game "Cells" (players 2) (equipment {{(board {board}) (piece "Disc" Each)}})
                    (rules (start (place Stack "Disc1" (sites Board) count:7)) (play (move Pass))
                        (end (if (all Passed) (result Mover Win)))))
                    (metadata (graphics (stackType {shape})))"#
            ));
            // Every place on these boards belongs to the site whose middle is the nearest.
            for piece in board.pieces.iter().filter(|piece| !piece.drawing.starts_with("number")) {
                let away = |spot: &&Spot| spot.at.distance(piece.at);
                let near = board.spots.iter().min_by(|a, b| away(a).total_cmp(&away(b))).unwrap();
                assert_eq!(near.place.site, piece.place.site, "{shape} {piece:?}");
            }
        }
    }
}

#[test]
fn a_ring_uses_the_room_of_a_cell_much_larger_than_the_others() {
    let (board, _) = opening(
        r#"(game "Yard" (players 2) (equipment {(piece "Disc" Each) (board (graph
            vertices:{{10 0} {7 7} {0 10} {-7 7} {-10 0} {-7 -7} {0 -10} {7 -7} {11 5}}
            edges:{{0 1} {1 2} {2 3} {3 4} {4 5} {5 6} {6 7} {7 0} {0 8} {8 1}}))})
            (rules (start {(place Stack "Disc1" 0 count:8) (place Stack "Disc1" 1 count:8)})
                (play (move Remove (sites Occupied by:Mover)))
                (end (if (no Moves Next) (result Mover Win)))))
            (metadata (graphics (stackType Ring)))"#,
    );
    let gaps = [0, 1].map(|site| {
        let ring: Vec<&Sprite> = board.pieces.iter().filter(|p| p.place.site == site).collect();
        ring[0].at.distance(ring[1].at) / ring[0].size
    });
    assert!(gaps[0].max(gaps[1]) > 1.0, "{gaps:?}");
    // The mark of a cell that can be touched goes around its pieces, and below them if they reach
    // out to the sides.
    assert!(!board.under.is_empty() && !board.over.is_empty());
    let marks: Vec<_> = board.under.iter().chain(&board.over).filter_map(Shape::bounds).collect();
    assert_eq!(board.spots.iter().filter(|spot| spot.usable == Use::Open).count(), 2);
    for piece in &board.pieces {
        let is_around = |(low, high): &(Pos, Pos)| {
            low.x < piece.at.x && low.y < piece.at.y && high.x > piece.at.x && high.y > piece.at.y
        };
        assert!(marks.iter().any(is_around), "{piece:?}");
    }
}

#[test]
fn free_sites_of_a_round_board_have_marks_of_a_useful_size() {
    let (board, _) = opening(
        r#"(game "Rings" (players 2) (equipment {(board (remove (concentric {0 0 8 8 8 8}) cells:{1}))
            (piece "Disc" Each)})
            (rules (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win)))))"#,
    );
    let dots: Vec<f32> =
        board.over.iter().filter_map(Shape::bounds).map(|(low, high)| high.x - low.x).collect();
    let (least, most) = dots.iter().fold((f32::MAX, 0.0f32), |(a, b), &c| (a.min(c), b.max(c)));
    assert_eq!(dots.len(), board.spots.iter().filter(|spot| spot.usable == Use::Open).count());
    assert!(dots.len() > 8 && least > most * 0.8, "{dots:?}");
}

#[test]
fn a_mark_leaves_the_form_of_a_piece_as_it_is() {
    // The marks over and under a piece on the board or in a hand, and whether they have corners.
    let marks = |piece: &str, scale: f32, at: &str, by: &str| {
        let scene = whole(&format!(
            r#"(game "Marked" (players 2) (equipment {{(board (square 3)) (hand Each) (piece "{piece}" Each)}})
                (rules (start (place "{piece}1" {at})) (play (move Remove (sites {by})))
                    (end (if (no Moves Next) (result Mover Win)))))
                (metadata (graphics (piece Scale {scale})))"#
        ));
        let panel = usize::from(by == "Hand Mover");
        let corners = |shapes: &[Shape]| {
            let paths = shapes.iter().filter_map(|shape| match shape {
                Shape::Path { path, .. } => Some(path),
                Shape::Text { .. } => None,
            });
            paths.map(|path| path.0.iter().any(|step| matches!(step, Step::Line(_)))).collect()
        };
        // The tray of a hand, its strip and its empty places lie below everything.
        let places = panel * 3;
        let panel = &scene.panels[panel];
        [corners(&panel.over), corners(&panel.under[places..])] as [Vec<bool>; 2]
    };
    let on_board = |piece, scale| marks(piece, scale, "4", "Occupied by:Mover");
    let in_hand = |piece, scale| marks(piece, scale, "(handSite P1)", "Hand Mover");
    let (ring, sides, none) = (vec![false; 2], vec![true; 2], vec![]);
    assert_eq!(on_board("Disc", 0.8), [ring.clone(), none.clone()]);
    assert_eq!(on_board("Rook", 0.9), [ring.clone(), none.clone()]);
    assert_eq!(on_board("Square", 0.9), [sides.clone(), none.clone()]);
    assert_eq!(in_hand("Square", 0.9), [none.clone(), ring.clone()]);
    // A ring below something that fills the site could not be seen.
    assert_eq!(in_hand("Disc", 1.1), [ring, none.clone()]);
    assert_eq!(in_hand("Square", 1.1), [sides, none]);
}

#[test]
fn the_number_of_pieces_on_a_line_is_written_on_the_line() {
    let (board, _) = opening(
        r#"(game "Lines" (players 2) (equipment {(board (square 3) use:Edge) (piece "Disc" Each)})
            (rules (start (place Stack "Disc1" 0 count:7)) (play (move Pass))
                (end (if (all Passed) (result Mover Win)))))
            (metadata (graphics (stackType None)))"#,
    );
    let spot = board.spots.iter().find(|spot| spot.place.site == 0).unwrap();
    let number = board.pieces.iter().find(|piece| piece.drawing == "number 7").unwrap();
    assert_eq!(number.at, spot.at);
}

#[test]
fn a_tile_lies_flat_under_others_and_hides_no_other_tile() {
    let [(pieces, spot, _), _] = stacked(&piled(r#""Slab1" "Disc2""#, ""));
    assert_eq!(pieces[0].at, spot.at);
    assert!(pieces[0].size > spot.reach * 1.9, "{pieces:?}");
    for (pieces, ..) in stacked(&piled(r#""Slab1" "Slab2""#, "")) {
        assert!(pieces[0].at.y > pieces[1].at.y + 0.5, "{pieces:?}");
    }
}

#[test]
fn lines_next_to_each_other_end_before_they_meet() {
    let line = |others: &str| {
        let text = format!(
            r#"(game "Wheel" (players 2)
            (equipment {{(board (concentric {{24}}) use:Vertex) (piece "Disc" Each)}})
            (rules (start {{(place Stack "Disc1" 0 count:9) {others}}})
                (play (move Pass)) (end (if (all Passed) (result Mover Win)))))
            (metadata (graphics (stackType TowardsCenter)))"#
        );
        let (board, _) = opening(&text);
        let line = board.pieces.iter().filter(|piece| piece.place.site == 0);
        let line: Vec<Pos> = line.map(|piece| piece.at).collect();
        assert_eq!(line.len(), 9);
        line[0].distance(line[8]) / 50.0
    };
    let next = r#"(place Stack "Disc2" 2 count:2)"#;
    let (alone, beside) = (line(""), line(next));
    assert!(alone > beside + 0.1 && beside > 0.4, "{alone} {beside}");
}

#[test]
fn the_label_of_a_stack_says_what_is_in_it() {
    let items = r#""Disc2" "Square1" "Disc1" "Disc1" "Disc1" "Disc2""#;
    let [(_, spot, _), _] = stacked(&piled(items, ""));
    let below = "Below it: Player 1 disc 3 times, Player 1 square, Player 2 disc";
    assert!(spot.label.ends_with(below), "{}", spot.label);
    let [(_, spot, _), _] = stacked(&piled(r#""Disc1" "Disc1""#, ""));
    assert!(spot.label.ends_with("top of a stack of 2"), "{}", spot.label);
}

#[test]
fn odd_settings_give_pictures_that_fit() {
    let equipment = r#"(piece "Pawn" Each) (piece " " Neutral) (tile "Way" numSides:4 { (path from:0 to:99 colour:-5) })
        (tile "Bar" P1 { F F R F }) (dice d:2 facesByDie:{{-7 2000000000}} num:1) (hand Each)"#;
    let odd = [
        "(piece Scale 0.0)",
        "(piece Scale -3.0)",
        "(piece Scale scaleX:1000000.0 scaleY:0.0000001)",
        "(piece Rotate degrees:-2147483648)",
        r#"(piece Rename "")"#,
        r#"(piece Rename "../../secret")"#,
        r#"(piece Families { })"#,
        r#"(piece Families { "" "Nobody" })"#,
        r#"(piece Foreground image:"no such picture" scale:900.0 offsetX:900.0)"#,
        r#"(piece Background text:"A very long text that no piece has room for" scale:-1.0)"#,
        "(piece Style NativeAmericanDice) (piece AddStateToName)",
        "(piece Style ExtendedShogi)",
        "(piece Style Tile)",
        "(piece Colour fillColour:(colour 0 0 0 0) strokeColour:(colour 0 0 0 0))",
        "(show Piece Value Middle scale:1000.0 offsetX:99.0) (show Piece State Top offsetImage:true)",
        "(stackType Backgammon 1000000.0 limit:0)",
    ];
    for graphics in odd {
        for specimen in pictures(equipment, graphics).into_values() {
            let boxes = specimen.shapes.iter().filter(|shape| matches!(shape, Shape::Path { .. }));
            for (low, high) in boxes.filter_map(Shape::bounds) {
                let sides = [low.x, low.y, high.x, high.y];
                assert!(sides.iter().all(|side| side.abs() < 0.7), "{graphics}: {sides:?}");
            }
        }
    }
}

#[test]
fn the_number_of_a_site_leaves_the_marks_of_its_piece_free() {
    /// Whether the number is to the right and below the middle of its site.
    fn side(start: &str, graphics: &str) -> (bool, bool) {
        let text = format!(
            r#"(game "Marks" (players 2) (equipment {{(board (square 3)) (piece "Disc" Each)}})
            (rules (start {{{start} (place "Disc1" 0)}})
                (play (if (and (= 1 (state at:4)) (= 1 (value Piece at:4))) (moveAgain) (move Pass)))
                (end (if (all Passed) (result Mover Win)))))
            (metadata (graphics {{{graphics}}}))"#
        );
        let scene = whole(&text);
        let board = &scene.panels[0];
        let spot = board.spots.iter().find(|spot| spot.place.site == 4).unwrap();
        let is_number = |piece: &&Sprite| piece.drawing.starts_with("number ");
        let number = board.pieces.iter().find(is_number).unwrap();
        (number.at.x > spot.at.x, number.at.y > spot.at.y)
    }
    let counted = |more: &str| side(&format!(r#"(place "Disc1" 4 count:5 {more})"#), "");
    assert_eq!(counted(""), (true, true));
    assert_eq!(counted("state:2"), (true, true));
    assert_eq!(counted("value:2"), (false, false));
    let tall = |more: &str, graphics: &str| {
        let lower = r#"(place Stack "Disc1" 4 count:9)"#;
        side(&format!(r#"{lower} (place Stack "Disc1" 4 {more})"#), graphics)
    };
    assert_eq!(tall("", ""), (true, false));
    assert_eq!(tall("value:2", ""), (true, false));
    assert_eq!(tall("state:2", ""), (false, false));
    // The author's own number has the upper left corner.
    assert_eq!(tall("state:2", "(show Piece State)"), (true, false));
}

#[test]
fn only_the_nearest_numbers_are_compared() {
    let numbers = (0..1000).map(|number| number * 2).collect();
    let near: Vec<i32> = super::nearest(&numbers, 100).collect();
    assert_eq!(near.len(), 33);
    assert!(near.iter().all(|number| (68..=132).contains(number)));
    assert_eq!(super::nearest(&[3, 9].into(), 5).collect::<Vec<_>>(), [3, 9]);
}

#[test]
fn places_with_the_same_coordinate_have_names_of_their_own() {
    let cells = ("Cell", "(scale 3 (square 1))", "B2, site 9, empty");
    let lines = ("Edge", "(scale 2 (square 2))", "Line A1 to C1, site 12, empty");
    for (kind, large, second) in [cells, lines] {
        let text = format!(
            r#"(game "Places" (players 2)
            (equipment {{(board (union (square 3) {large}) use:{kind}) (piece "Disc" Each)}})
            (rules (play (move Add (to (sites Empty {kind})))) (end (if (no Moves Next) (result Mover Win)))))"#
        );
        let scene = whole(&text);
        let labels: Vec<_> = scene.panels[0].spots.iter().map(|spot| &spot.label).collect();
        assert!(labels.iter().any(|label| *label == second), "{labels:?}");
        assert_eq!(labels.iter().collect::<BTreeSet<_>>().len(), labels.len(), "{labels:?}");
    }
}
