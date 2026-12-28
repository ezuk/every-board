//! Loads games from the pack that comes with the product.

use std::fs;
use std::path::{Path, PathBuf};

use ludii_app::load::{Reading, about, name_in, world};
use ludii_app::pack::{Entry, File, Listing, Pack};
use ludii_app::scene::picture::TOGETHER;
use ludii_app::scene::{Look, Preferences};
pub(crate) use ludii_app::testing::boards::selection;
use ludii_core::budget::Budget;
use ludii_core::equipment::Equipment;
use ludii_core::error::{Error, ErrorKind};
use ludii_core::game::{Game, Match, RoundName, players};
use ludii_core::text::{self, Library, Selection, Source};

use crate::chance::JavaChance;
use crate::{reference, suite, touch};

/// The game that "Try a game" opens in both apps: short, known to many and playable.
const FIRST: &str = "board/race/escape/Dodgem";

/// Games that many people know, for the top of the library. They show what there is: one or two of each
/// family, from several parts of the world.
const KNOWN: &[&str] = &[
    "board/war/replacement/checkmate/chess/Chess",
    "board/war/leaping/diagonal/English Draughts",
    "board/space/territory/Go",
    "board/race/escape/Backgammon",
    "board/space/line/Connect Four",
    "board/space/territory/Reversi",
    "board/space/line/Nine Men's Morris",
    "board/race/fill/Chinese Checkers",
    "board/sow/two_rows/Oware",
    "board/sow/two_rows/Kalah",
    "board/war/custodial/Hnefatafl",
    "board/race/escape/Royal Game of Ur",
    "board/hunt/Fox and Geese",
    "board/war/replacement/checkmate/shogi/Shogi",
    "board/war/replacement/checkmate/xiangqi/Xiangqi",
    "board/space/connection/Hex",
    "board/race/escape/Pachisi",
    "board/race/reach/Quoridor",
    "board/space/line/Gomoku",
    "board/space/line/Tic-Tac-Toe",
    "math/graph/Dots and Boxes",
    "puzzle/planning/Peg Solitaire",
    "puzzle/deduction/Sudoku",
    "puzzle/planning/2048",
];

/// A game with its rules matched to the language.
pub(crate) struct Loaded {
    /// What can be chosen before the game starts.
    pub(crate) menu: text::Menu,
    /// The full text and what it says.
    pub(crate) reading: Reading,
}

/// Where the text of a game is. A name without folders is one of the games written for this
/// project.
pub(crate) fn path(game: &str) -> PathBuf {
    let folder = if game.contains('/') { "games/lud" } else { "fixtures/games" };
    reference::root().join(format!("{folder}/{game}.lud"))
}

/// Loads a game as the player chose it.
pub(crate) fn load(
    game: &str,
    choose: impl FnOnce(&text::Menu) -> Result<Selection, String>,
    library: &Library,
) -> Result<Loaded, String> {
    load_text(Source { name: game, text: &file_text(game)? }, choose, library)
}

/// What is in the file of a game.
pub(crate) fn file_text(game: &str) -> Result<String, String> {
    reference::read(&path(game))
}

/// Loads a game from its text.
pub(crate) fn load_text(
    source: Source,
    choose: impl FnOnce(&text::Menu) -> Result<Selection, String>,
    library: &Library,
) -> Result<Loaded, String> {
    let budget = Budget::unlimited();
    let menu = text::menu(source, &budget).map_err(|e| e.to_string())?;
    let reading = Reading::new(source, &choose(&menu)?, library, &budget);
    Ok(Loaded { menu, reading: reading.map_err(|e| e.to_string())? })
}

/// The games and shared definitions that come with both apps.
pub(crate) fn product() -> Result<Pack, String> {
    let (root, library) = (reference::root().join("games"), library()?);
    let definitions: Result<Vec<_>, String> = reference::files(&root.join("def"), "def")?
        .iter()
        .map(|file| {
            let name = file.strip_prefix(&root).unwrap_or(file).to_string_lossy().into_owned();
            Ok(File { name, text: reference::read(file)? })
        })
        .collect();
    let games = suite::map(&reference::games()?, |id| entry(id, &library))?;
    let games: Result<Vec<_>, String> = games.into_iter().collect();
    let origin = format!("Ludii {}", reference::VERSION);
    let mut pack = Pack::new(origin, definitions?, games?);
    pack.first = Some(FIRST.to_owned());
    for id in KNOWN.iter().chain([&FIRST]) {
        pack.game(id).ok_or_else(|| format!("there is no game {id} for the top of the library"))?;
    }
    pack.known = KNOWN.iter().map(|id| (*id).to_owned()).collect();
    Ok(pack)
}

/// Writes everything that comes with the apps to a folder: all games as `pack.json`, and pictures of
/// their boards as `pictures/0.json` and so on.
pub(crate) fn write(folder: &str) -> Result<bool, String> {
    let (pack, library) = (product()?, library()?);
    let bytes = pack.write().map_err(|e| e.to_string())?;
    let folder = Path::new(folder);
    save(&folder.join("pack.json"), &bytes)?;
    println!("{} games, {} bytes", pack.games.len(), bytes.len());
    write_pictures(&folder.join("pictures"), &pack.games, &library)?;
    Ok(true)
}

/// Writes how the boards look at the start, a few games to a file. A file is a list in the order of
/// the library, with `null` for a game without a board.
fn write_pictures(folder: &Path, games: &[Entry], library: &Library) -> Result<(), String> {
    let pictures = suite::map(games, |game| {
        let mut session = touch::opening(&game.listing.id, library)?;
        session.look();
        session.prefer(Preferences { dyed: true, ..Preferences::default() });
        session.view().scene.picture().ok_or_else(|| "there is no board".to_owned())
    })?;
    let missing = pictures.iter().filter(|picture| picture.is_err()).count();
    let pictures: Vec<_> = pictures.into_iter().map(Result::ok).collect();
    let mut size = 0;
    for (number, some) in pictures.chunks(TOGETHER).enumerate() {
        let bytes = serde_json::to_vec(some).map_err(|e| e.to_string())?;
        size += bytes.len();
        save(&folder.join(format!("{number}.json")), &bytes)?;
    }
    println!("{} pictures, {size} bytes, {missing} missing", pictures.len() - missing);
    Ok(())
}

/// Writes a file whole: another program sees the old one or the new one, never a part.
pub(crate) fn save(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let unfinished = path.with_extension(format!("{}.part", std::process::id()));
    let written = fs::write(&unfinished, bytes).and_then(|()| fs::rename(&unfinished, path));
    written.map_err(|e| format!("{}: {e}", path.display()))
}

/// A game as the pack holds it.
pub(crate) fn entry(id: &str, library: &Library) -> Result<Entry, String> {
    Ok(Entry { listing: listing(id, library)?, text: file_text(id)? })
}

/// What the library shows of a game.
pub(crate) fn listing(id: &str, library: &Library) -> Result<Listing, String> {
    let loaded = load(id, |_| Ok(Selection::default()), library)?;
    // A match is for as many players as its games.
    let first = load_first(id, |_| Ok(Selection::default()), library)?;
    let about = about(&loaded.reading.text, &Budget::unlimited());
    let name = name_in(&loaded.reading.call).ok_or_else(|| format!("{id} has no name"))?;
    Ok(Listing {
        id: id.to_owned(),
        name: name.to_owned(),
        kind: kind(id).to_owned(),
        summary: about.summary().to_owned(),
        players: players(&first.reading.call).unsigned_abs(),
        aliases: about.aliases,
        world: world(&loaded.reading.text, &Budget::unlimited()),
    })
}

/// What the library calls the kind of game that is in a folder.
fn kind(id: &str) -> &'static str {
    const KINDS: [(&str, &str); 19] = [
        ("board/hunt/", "Hunt"),
        ("board/race/", "Race"),
        ("board/sow/", "Sowing"),
        ("board/space/blocking/", "Blocking"),
        ("board/space/connection/", "Connection"),
        ("board/space/group/", "Connection"),
        ("board/space/line/", "Line"),
        ("board/space/pattern/", "Line"),
        ("board/space/territory/", "Territory"),
        ("board/war/replacement/checkmate/", "Chess family"),
        ("board/war/leaping/", "Draughts family"),
        ("board/war/", "War"),
        ("experimental/", "Experimental"),
        ("math/", "Mathematical"),
        ("dominoes/", "Dominoes"),
        ("puzzle/deduction/", "Number puzzle"),
        ("puzzle/", "Puzzle"),
        ("simulation/", "Simulation"),
        ("subgame/", "Race"),
    ];
    KINDS.iter().find(|(folder, _)| id.starts_with(folder)).map_or("Other", |(_, kind)| kind)
}

/// Loads the first game of a match, or the game itself when it is not a match.
pub(crate) fn load_first(
    game: &str,
    choose: impl FnOnce(&text::Menu) -> Result<Selection, String>,
    library: &Library,
) -> Result<Loaded, String> {
    let loaded = load(game, choose, library)?;
    match Match::round_names(&loaded.reading.call).into_iter().next() {
        Some(round) => Ok(Loaded { reading: load_round(round, library)?, ..loaded }),
        None => Ok(loaded),
    }
}

/// Reads the game that a round of a match is played with.
pub(crate) fn load_round(round: RoundName, library: &Library) -> Result<Reading, String> {
    Reading::of_round(round, library, &Budget::unlimited()).map_err(|e| e.to_string())
}

/// Builds a loaded game or match, with all of its rounds.
pub(crate) fn build_match(loaded: &Loaded, library: &Library) -> Result<Match, String> {
    build_with_looks(loaded, library).map(|(game, _)| game).map_err(|e| e.to_string())
}

/// Like [`build_match`], but gives nothing for a game that needs something left out of this version.
pub(crate) fn build_supported(loaded: &Loaded, library: &Library) -> Result<Option<Match>, String> {
    match build_with_looks(loaded, library) {
        Ok((game, _)) => Ok(Some(game)),
        Err(problem) if matches!(problem.kind(), ErrorKind::Unsupported { .. }) => Ok(None),
        Err(problem) => Err(problem.to_string()),
    }
}

/// Builds a loaded game or match, and reads how each of its games should look.
pub(crate) fn build_with_looks(
    loaded: &Loaded,
    library: &Library,
) -> Result<(Match, Vec<Look>), Error> {
    loaded.reading.build(library, &mut maps(), &Budget::unlimited())
}

/// The shared definitions of the game pack, and Java's computer players.
pub(crate) fn library() -> Result<Library, String> {
    library_with(None)
}

/// The library together with the settings of Java's own computer players. The product leaves them
/// out, but Java's expanded texts hold them.
pub(crate) fn library_as_java() -> Result<Library, String> {
    library_with(Some(&reference::ludii().join("Common/res/def_ai")))
}

fn library_with(players: Option<&Path>) -> Result<Library, String> {
    let mut library = Library::new();
    for game in reference::games()? {
        library.add_game(&game, &file_text(&game)?);
    }
    let pack = reference::root().join("games");
    let mut files = reference::files(&pack.join("def"), "def")?;
    if let Some(players) = players {
        files.extend(reference::files(players, "def")?);
    }
    files.sort();
    for file in files {
        let name = file.strip_prefix(&pack).unwrap_or(&file).to_string_lossy();
        library.add_definition(&name, &reference::read(&file)?).map_err(|e| e.to_string())?;
    }
    Ok(library)
}

/// Names everything in a loaded game that the engine does not support.
pub(crate) fn gaps(loaded: &Loaded) -> Result<Vec<String>, Error> {
    let call = &loaded.reading.call;
    let equipment = Equipment::build(call, &Budget::unlimited())?;
    let feature = |gap: Error| match gap.kind() {
        ErrorKind::Unsupported { feature } => feature.clone(),
        _ => gap.message().to_owned(),
    };
    Ok(Game::gaps(call, &equipment, &|_| None).into_iter().map(feature).collect())
}

/// Builds a loaded game that is not a match.
pub(crate) fn build(loaded: &Loaded) -> Result<Game, Error> {
    loaded.reading.build_game(&mut maps(), &Budget::unlimited())
}

/// What draws random maps. Java draws them anew each time, so any numbers will do.
fn maps() -> JavaChance {
    JavaChance::restore([0; 8])
}
