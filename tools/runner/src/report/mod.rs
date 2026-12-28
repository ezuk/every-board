//! Joins what the checks have written into one table: how far the evidence goes for each game.
//! What has not been run stays unknown.

mod sources;
mod state;

use std::collections::BTreeMap;
use std::path::PathBuf;

use sources::{Source, States};
use state::State;

use crate::{pack, reference, suite};

const DOCUMENT: &str = "docs/COMPATIBILITY.md";
const TABLE: &str = "docs/compatibility.tsv";

/// The browsers that the website is tested in on a Mac.
const BROWSERS: [&str; 3] =
    ["report-web-chromium.jsonl", "report-web-firefox.jsonl", "report-web-webkit.jsonl"];

/// The files that are joined, the ones a check has not written left out.
struct Sources(BTreeMap<&'static str, Source>);

impl Sources {
    const NAMES: [&str; 7] = [
        "games.tsv",
        "score.tsv",
        "records.tsv",
        "plays.tsv",
        "computer.tsv",
        "report-wasm.jsonl",
        "report-ios.jsonl",
    ];
    /// Reports that the owner's phone sends: from the app, and from the website in Safari.
    const PHONE: [&str; 2] = ["report-iphone.jsonl", "report-safari.jsonl"];

    fn read(folders: &[PathBuf]) -> Result<Self, String> {
        let mut found = BTreeMap::new();
        for name in Self::NAMES.into_iter().chain(Self::PHONE).chain(BROWSERS) {
            if let Some(source) = Source::newest(name, folders)? {
                found.insert(name, source);
            }
        }
        // Both have the name endings.tsv: what recordings miss, and what became of it.
        let folders = [vec![reference::oracle("")], vec![reference::root().join("fixtures")]];
        for (name, folder) in ["missing endings", "endings"].into_iter().zip(folders) {
            if let Some(source) = Source::newest("endings.tsv", &folder)? {
                found.insert(name, source);
            }
        }
        Ok(Self(found))
    }

    /// What a file says about every game. Nothing if it has not been written.
    fn states(&self, name: &str, read: impl Fn(&Source) -> States) -> States {
        self.0.get(name).map(read).unwrap_or_default()
    }
}

/// One column of the table.
struct Column {
    title: &'static str,
    /// What `yes` stands for.
    meaning: &'static str,
    states: States,
}

impl Column {
    fn state(&self, game: &str) -> State {
        self.states.get(game).cloned().unwrap_or_default()
    }
}

/// Joins two columns: a game passes if it passes both. The second one has more to say.
fn both(first: &States, second: &States) -> States {
    let next = |game: &String| second.get(game).cloned().unwrap_or_default();
    first.iter().map(|(game, state)| (game.clone(), state.clone().and(|| next(game)))).collect()
}

/// What Java did with a game: replayed its recordings, or played it at random.
fn java(sources: &Sources) -> States {
    let mut survey = sources.states("games.tsv", sources::java);
    for (game, state) in sources.states("records.tsv", sources::turns) {
        let known = survey.entry(game).or_default();
        if !known.is_yes() && state.is_yes() {
            *known = State::Yes("Java plays it at random".into());
        }
    }
    survey
}

/// Whether the endings that a game can have were compared. Most recordings end as they should. The
/// others need a play that Java made for the purpose.
fn endings(sources: &Sources, matches: &States) -> States {
    let mut endings = sources.states("missing endings", sources::missing_endings);
    if endings.is_empty() {
        return States::new();
    }
    endings.extend(sources.states("endings", sources::endings));
    let recorded = || State::Yes("in its recordings".into());
    let judge = |(game, state): (&String, &State)| {
        let next = || endings.get(game).cloned().unwrap_or_else(recorded);
        (game.clone(), state.clone().and(next))
    };
    matches.iter().map(judge).collect()
}

/// The website in every browser that has run.
fn website(sources: &Sources) -> States {
    let mut all = States::new();
    for browser in BROWSERS {
        for (game, state) in sources.states(browser, sources::app) {
            let known = all.remove(&game).unwrap_or_else(State::yes);
            all.insert(game, known.and(|| state));
        }
    }
    all
}

/// Whether a game opens in the WASM engine, in Node or in a browser.
fn browser_compile(sources: &Sources) -> States {
    let mut all = sources.states("report-wasm.jsonl", sources::opened);
    for browser in BROWSERS {
        all.extend(sources.states(browser, sources::opened));
    }
    all
}

fn columns(sources: &Sources) -> Vec<Column> {
    let score = |step| sources.states("score.tsv", |score| sources::score(score, step));
    let records = |read: fn(&Source) -> States| sources.states("records.tsv", read);
    let matches = score(2);
    let column = |title, meaning, states| Column { title, meaning, states };
    vec![
        column(
            "Java",
            "Ludii itself replays the recordings of the game, or plays it at random",
            java(sources),
        ),
        column(
            "Rust",
            "the engine on the Mac replays every recording of the game exactly",
            matches.clone(),
        ),
        column("browser engine", "the engine as WASM opens the game", browser_compile(sources)),
        column(
            "first position",
            "the first position is Java's, with every option and ruleset",
            both(&score(1), &records(sources::first_position)),
        ),
        column(
            "every turn",
            "the recordings and Java's own random plays agree at every turn",
            both(&matches, &records(sources::turns)),
        ),
        column(
            "endings",
            "a win and a natural end were compared, or cannot happen",
            endings(sources, &matches),
        ),
        column(
            "long plays",
            "Java's plays of up to 300 turns agree",
            sources.states("plays.tsv", sources::long_plays),
        ),
        column(
            "website",
            "the website plays every recording by touch and paints it, in each browser under Sources",
            website(sources),
        ),
        column(
            "Safari on iPhone",
            "the same in Safari on a real iPhone",
            sources.states("report-safari.jsonl", sources::app),
        ),
        column(
            "iPhone simulator",
            "the iPhone app plays every recording by touch and paints it, in the simulator",
            sources.states("report-ios.jsonl", sources::app),
        ),
        column(
            "iPhone",
            "the same on a real iPhone",
            sources.states("report-iphone.jsonl", sources::app),
        ),
        column(
            "computer",
            "the computer opponent makes legal moves in time",
            sources.states("computer.tsv", sources::computer),
        ),
    ]
}

/// The table with every detail, a line for each game.
fn table(games: &[String], columns: &[Column]) -> String {
    let titles: Vec<&str> = columns.iter().map(|column| column.title).collect();
    let mut text = format!("# game\t{}\n", titles.join("\t"));
    for game in games {
        let states: Vec<String> = columns.iter().map(|column| column.state(game).text()).collect();
        text += &format!("{game}\t{}\n", states.join("\t"));
    }
    text
}

/// How many games there are in each state, a line for each column.
fn summary(games: &[String], columns: &[Column]) -> String {
    let words = State::WORDS;
    let mut text = format!("| Column | {} | What yes means |\n", words.join(" | "));
    text += &format!("| --- |{} --- |\n", " ---: |".repeat(words.len()));
    for column in columns {
        let states: Vec<&str> = games.iter().map(|game| column.state(game).word()).collect();
        let count = |word: &str| states.iter().filter(|state| **state == word).count();
        let counts: Vec<String> = words.map(|word| count(word).to_string()).to_vec();
        text += &format!("| {} | {} | {} |\n", column.title, counts.join(" | "), column.meaning);
    }
    text
}

/// Where each column comes from: the files, and how they were made.
fn origins(sources: &Sources) -> String {
    let line = |source: &Source| {
        let name = source.path.file_name().unwrap_or_default().to_string_lossy();
        format!("| `{name}` | {} |\n", source.made.replace('|', ","))
    };
    let rows: String = sources.0.values().map(line).collect();
    format!("| File | What its first line says |\n| --- | --- |\n{rows}")
}

/// One word for each game and column.
fn games_table(games: &[String], columns: &[Column]) -> String {
    let titles: Vec<&str> = columns.iter().map(|column| column.title).collect();
    let mut text =
        format!("| Game | {} |\n|{}\n", titles.join(" | "), " --- |".repeat(titles.len() + 1));
    for game in games {
        let words: Vec<&str> = columns.iter().map(|column| column.state(game).word()).collect();
        text += &format!("| {game} | {} |\n", words.join(" | "));
    }
    text
}

fn document(games: &[String], columns: &[Column], sources: &Sources) -> String {
    format!(
        "# Compatibility\n\n\
         Written by `ludii report` from what the checks have written. Do not edit it.\n\n\
         Each line is about one of the {} games of Ludii {}, with its first ruleset and options \
         unless the column says otherwise. `unknown` means that nothing was run, or not everything \
         that is needed. `compatibility.tsv` beside this file has the same table with the reasons \
         and numbers.\n\n\
         Java's own random plays are at most 60 turns long for a game and 15 for an option or \
         ruleset, and long plays at most 300. A play that was cut off there says nothing about the \
         ending.\n\n\
         This table was written at commit `{}`. \"Sources\" says which engine a result is of.\n\n\
         ## Summary\n\n{}\n## Sources\n\n{}\n## Games\n\n{}",
        games.len(),
        reference::VERSION,
        suite::revision(),
        summary(games, columns),
        origins(sources),
        games_table(games, columns),
    )
}

/// Writes the table to `docs`, from the newest results in `target` and in other folders.
pub(crate) fn run(folders: &[&str]) -> Result<bool, String> {
    let root = reference::root();
    let own = [root.join("target/checks"), root.join("target/apps"), reference::oracle("")];
    let folders: Vec<PathBuf> = own.into_iter().chain(folders.iter().map(PathBuf::from)).collect();
    let (games, sources) = (reference::games()?, Sources::read(&folders)?);
    let columns = columns(&sources);
    // Both are made before one is saved, which changes what Git says of the commit.
    let (table, document) = (table(&games, &columns), document(&games, &columns, &sources));
    pack::save(&root.join(TABLE), table.as_bytes())?;
    pack::save(&root.join(DOCUMENT), document.as_bytes())?;
    for column in &columns {
        let count = |word| games.iter().filter(|game| column.state(game).word() == word).count();
        println!(
            "{:<18}{:>5} yes {:>5} no {:>5} unknown of {}",
            column.title,
            count("yes"),
            count("no"),
            count("unknown"),
            games.len()
        );
    }
    Ok(columns.iter().all(|column| games.iter().all(|game| column.state(game).word() != "no")))
}

#[cfg(test)]
mod tests;
