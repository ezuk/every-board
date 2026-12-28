use ludii_app::scene::shape::{Colour, Ink, Path, Role, Shape, pos};

use super::*;

const PLACE: Spot = Spot { x: 10.0, y: 10.0, scale: 1.0 };

/// The engine's image of some shapes in a square of 100 units, and the texts.
fn paint(shapes: Vec<Shape>) -> (Pixmap, Vec<Writing>) {
    let mut canvas = Canvas::new(120, 120, false).unwrap();
    canvas
        .picture(&Picture { width: 100.0, height: 100.0, shapes, ..Picture::default() }, PLACE)
        .unwrap();
    (canvas.image, canvas.writings)
}

fn line(ends: [(f32, f32); 2], width: f32) -> Shape {
    let ink = Colour::hex(0x203040).into();
    let stroke = Some(ludii_app::scene::shape::Stroke { ink, width, dash: <_>::default() });
    Shape::Path { path: Path::line(ends.map(|(x, y)| pos(x, y))), fill: None, stroke }
}

fn at(image: &Pixmap, x: usize, y: usize) -> [u8; 3] {
    let pixel = image.pixels()[(y + 10) * image.width() as usize + x + 10];
    [pixel.red(), pixel.green(), pixel.blue()]
}

fn difference(a: Vec<Shape>, b: Vec<Shape>) -> Option<String> {
    let ((a, writings), (b, _)) = (paint(a), paint(b));
    compare(&Image::new(&a), &Image::new(&b), &writings).problem()
}

#[test]
fn a_very_short_line_is_a_dot() {
    let (image, _) = paint(vec![line([(50.0, 50.0), (50.0, 50.01)], 20.0)]);
    assert_eq!(at(&image, 50, 50), [0x20, 0x30, 0x40]);
    assert_eq!(at(&image, 50, 42), [0x20, 0x30, 0x40]);
    // The corners of the square around it stay free.
    assert_eq!(at(&image, 42, 42), [0xFF; 3]);
}

#[test]
fn colours_change_in_the_dark() {
    let square = |x: f32, ink: Ink| Shape::Path {
        path: Path::rectangle(pos(x, 0.0), 40.0, 40.0),
        fill: Some(ink),
        stroke: None,
    };
    let shapes = vec![square(0.0, Colour::hex(0x336699).into()), square(50.0, Role::Target.into())];
    let night = [("#336699".to_owned(), "#804020".to_owned())].into();
    let picture =
        Picture { width: 100.0, height: 100.0, shapes, night, bare: true, ..Picture::default() };
    let colours = |dark: bool| {
        let mut canvas = Canvas::new(120, 120, dark).unwrap();
        canvas.picture(&picture, PLACE).unwrap();
        [(20, 20), (70, 20), (50, 80)].map(|(x, y)| at(&canvas.image, x, y))
    };
    assert_eq!(colours(false), [[0x33, 0x66, 0x99], [0x2B, 0x21, 0x40], [0xFF; 3]]);
    assert_eq!(colours(true), [[0x80, 0x40, 0x20], [0xFF, 0x9B, 0x85], [0xB9, 0x8A, 0x5C]]);
}

#[test]
fn a_dotted_line_has_round_dots() {
    let mut dotted = line([(10.0, 50.0), (90.0, 50.0)], 10.0);
    let Shape::Path { stroke: Some(stroke), .. } = &mut dotted else { panic!("a line") };
    stroke.dash = ludii_app::scene::shape::Dash::Dotted;
    let (image, _) = paint(vec![dotted]);
    assert_eq!(at(&image, 10, 50), [0x20, 0x30, 0x40]);
    assert_eq!(at(&image, 35, 50), [0x20, 0x30, 0x40]);
    assert_eq!(at(&image, 22, 50), [0xFF; 3]);
}

#[test]
fn a_shift_of_less_than_a_pixel_is_no_difference() {
    let shifted = |by: f32| vec![line([(20.0 + by, 20.0), (70.0 + by, 60.0)], 6.0)];
    assert_eq!(difference(shifted(0.0), shifted(0.4)), None);
    assert!(difference(shifted(0.0), shifted(3.0)).is_some());
}

#[test]
fn a_line_without_its_round_ends_is_found() {
    let whole = vec![line([(20.0, 50.0), (80.0, 50.0)], 8.0)];
    let square = |from: f32, to: f32| Shape::Path {
        path: Path::rectangle(pos(from, 46.0), to - from, 8.0),
        fill: Some(Colour::hex(0x203040).into()),
        stroke: None,
    };
    assert!(difference(whole.clone(), vec![square(20.0, 80.0)]).is_some());
    assert!(difference(vec![square(20.0, 80.0)], whole).is_some());
}

#[test]
fn a_missing_or_wrongly_coloured_dot_is_found() {
    let dot = |ink: Ink| Shape::Path {
        path: Path::circle(pos(30.0, 30.0), 3.0),
        fill: Some(ink),
        stroke: None,
    };
    let target = || vec![dot(Role::Target.into())];
    assert!(difference(target(), vec![]).is_some());
    assert!(difference(vec![], target()).is_some());
    assert!(difference(target(), vec![dot(Role::Selected.into())]).is_some());
    assert_eq!(difference(target(), target()), None);
}

#[test]
fn a_faint_shape_that_is_missing_is_found() {
    // The colours of a hole and of the board around it, which are close to each other.
    let shape = |radius: f32, ink: u32| Shape::Path {
        path: Path::circle(pos(50.0, 50.0), radius),
        fill: Some(Colour::hex(ink).into()),
        stroke: None,
    };
    let board = || shape(45.0, 0xC8_9A61);
    assert!(difference(vec![board(), shape(8.0, 0x8B_6C44)], vec![board()]).is_some());
    assert!(difference(vec![board()], vec![board(), shape(8.0, 0xB4_8C58)]).is_some());
}

fn text(size: f32) -> Shape {
    let ink = Colour::hex(0x203040).into();
    Shape::Text { text: "I".into(), at: pos(50.0, 50.0), size, ink, rim: None, bold: false }
}

/// A bar around the middle, moved by so much.
fn bar(wide: f32, tall: f32, right: f32, down: f32, ink: u32) -> Shape {
    let corner = pos(50.0 - wide / 2.0 + right, 50.0 - tall / 2.0 + down);
    Shape::filled(Path::rectangle(corner, wide, tall), Colour::hex(ink))
}

/// What is said about the letter I if an app paints it so wide, tall and far from the middle.
fn letter(wide: f32, tall: f32, right: f32, down: f32, ink: u32) -> Option<String> {
    difference(vec![text(40.0)], vec![bar(wide, tall, right, down, ink)])
}

#[test]
fn text_is_judged_by_its_place_size_and_colour() {
    assert_eq!(letter(4.0, 29.0, 0.0, 0.0, 0x203040), None);
    assert_eq!(letter(4.0, 30.0, 1.0, -1.0, 0x203040), None, "another font");
    assert!(letter(4.0, 0.0, 0.0, 0.0, 0x203040).unwrap().contains("missing"));
    assert!(letter(4.0, 25.0, 0.0, 0.0, 0x203040).unwrap().contains("tall"), "15% smaller");
    assert!(letter(29.0, 4.0, 0.0, 0.0, 0x203040).unwrap().contains("tall"), "on its side");
    assert!(letter(4.0, 29.0, 0.0, 8.0, 0x203040).unwrap().contains("low"));
    assert!(letter(4.0, 29.0, 9.0, 0.0, 0x203040).unwrap().contains("right"));
    assert!(letter(4.0, 29.0, 0.0, 0.0, 0xB02020).unwrap().contains("colour"));
}

#[test]
fn text_is_judged_by_its_weight_and_the_line_around_it() {
    let kind = |is_bold: bool, is_lined: bool| {
        let mut shape = text(40.0);
        let Shape::Text { rim, bold, .. } = &mut shape else { panic!("a text") };
        *bold = is_bold;
        *rim = is_lined.then_some(Colour::hex(0xB3261E).into());
        shape
    };
    let thin = || bar(4.0, 29.0, 0.0, 0.0, 0x203040);
    let bold = || bar(6.0, 29.0, 0.0, 0.0, 0x203040);
    let line = |wide: f32| bar(wide + 7.2, 36.2, 0.0, 0.0, 0xB3261E);
    let painted = |text: Shape, painted: Vec<Shape>| difference(vec![text], painted);
    assert_eq!(painted(kind(false, false), vec![thin()]), None);
    assert_eq!(painted(kind(true, false), vec![bold()]), None);
    assert_eq!(painted(kind(false, true), vec![line(4.0), thin()]), None);
    assert_eq!(painted(kind(true, true), vec![line(6.0), bold()]), None);
    assert!(painted(kind(true, false), vec![thin()]).unwrap().contains("not bold"));
    assert!(painted(kind(false, false), vec![bold()]).unwrap().contains("bold"));
    assert!(painted(kind(false, true), vec![thin()]).unwrap().contains("a line of"));
    // Where a line of the board hides the tips of the letters, they are measured roughly.
    let on_board = |shape: Shape| vec![bar(90.0, 8.0, 0.0, -14.0, 0x304050), shape];
    let app = on_board(line(4.0)).into_iter().chain([thin()]).collect();
    assert_eq!(difference(on_board(kind(false, true)), app), None);
}

#[test]
fn every_letter_of_the_made_up_table_is_measured_and_goes_around_with_its_piece() {
    let library = pack::library().unwrap();
    let Art::Scene(scene) = cases::letters(&library).unwrap() else { panic!("a table") };
    let mut canvas = Canvas::new(600, 400, false).unwrap();
    canvas.panel(&scene, &scene.panels[0], Spot { x: 0.0, y: 0.0, scale: 5.0 });
    let writings = canvas.writings;
    assert_eq!(writings.len(), 9);
    for (at, text) in writings.iter().enumerate() {
        assert!(!text.covered && !writings[..at].iter().any(|other| text.touches(other)));
    }
    // The letter is above the middle of the piece.
    let place = |at: usize| (writings[at].x, writings[at].y);
    assert_eq!(place(4), (75.0, 267.5));
    assert_eq!(place(6), (322.5, 290.0), "a quarter turn");
}

#[test]
fn a_very_small_text_only_has_to_leave_a_trace() {
    let faint = Shape::Path {
        path: Path::rectangle(pos(49.0, 48.0), 2.0, 4.0),
        fill: Some(Colour::hex(0xB8_BEB6).into()),
        stroke: None,
    };
    assert_eq!(difference(vec![text(5.0)], vec![faint]), None);
    assert!(difference(vec![text(5.0)], vec![]).unwrap().contains("missing"));
}

#[test]
fn the_sample_has_games_with_a_piece_in_hand() {
    let library = pack::library().unwrap();
    let art = cases::art("board/war/replacement/checkmate/chess/Chess", Moment::Play, &library);
    let Some(Art::Scene(scene)) = art.unwrap() else { panic!("a table") };
    let drawn = serde_json::to_string(&scene).unwrap();
    for role in ["target", "selected", "recent"] {
        assert!(drawn.contains(&format!("\"{role}\"")), "{role}");
    }
}

#[test]
fn the_styles_of_a_game_are_found() {
    let library = pack::library().unwrap();
    let styles = |game: &str| {
        let text = pack::load_first(game, |_| Ok(<_>::default()), &library).unwrap().reading.text;
        cases::styles(&text).into_iter().collect::<Vec<_>>()
    };
    assert_eq!(styles("board/race/escape/Kiz Tavlasi"), ["the style Backgammon"]);
    let shogi = styles("board/war/replacement/checkmate/shogi/Seireigi");
    assert_eq!(shogi, ["the style ExtendedShogi", "the style Shogi"]);
}
