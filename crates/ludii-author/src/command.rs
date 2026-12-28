//! The commands of the checker. The native tool and the Node package read the files and print the
//! answers, and everything between that happens here.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write};

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::spelling::nearest;
use ludii_core::text::{self, Library, Menu, Selection, Source};
use serde::Serialize;
use serde_json::{Value, json};

use crate::compare::{self, Settings};
use crate::coverage::{self, Unused};
use crate::games::{self, Plan, Results};
use crate::meaning::{self, meaning};
use crate::playing::Playing;
use crate::reading::{Finding, Level, Read, Reading, read};
use crate::{forms, picture, position, puzzle, scenario};

/// The work that reading one file may take.
const READING: u64 = 2_000_000_000;
/// How many games are played with each option.
const WITH_OPTION: usize = 20;
/// The most moves that a summary lists.
const LISTED: usize = 60;
/// What can stand in a file of scenarios.
const SCENARIOS: &str = include_str!("scenarios.txt");

/// What a command has to say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// What to print.
    pub text: String,
    /// 0 if all is well, 1 if something is wrong with the file, 2 if the command was not understood.
    pub code: u8,
    /// A file to write, with its content.
    pub file: Option<(String, Vec<u8>)>,
}

/// A command as its author reads about it.
struct Command {
    name: &'static str,
    /// What it takes, in order.
    takes: &'static str,
    about: &'static str,
    /// The names of its options, besides those that every command has.
    options: &'static [&'static str],
}

const COMMANDS: &[Command] = &[
    Command {
        name: "try",
        takes: "<file>",
        about: "Everything about a file: mistakes, meaning, first moves, many games, unused rules",
        options: &["games", "computer", "seed", "work", "all-options", "option", "ruleset"],
    },
    Command {
        name: "read",
        takes: "<file>",
        about: "Finds the mistakes in a file, without playing it",
        options: &["option", "ruleset"],
    },
    Command {
        name: "describe",
        takes: "<file>",
        about: "Players, board, pieces, opening, options and what the rules use",
        options: &["option", "ruleset"],
    },
    Command {
        name: "expand",
        takes: "<file>",
        about: "Writes the file out with every definition and option filled in",
        options: &["option", "ruleset"],
    },
    Command {
        name: "moves",
        takes: "<file>",
        about: "Lists the legal moves in words, at the start or after some steps",
        options: &["steps", "option", "ruleset"],
    },
    Command {
        name: "test",
        takes: "<file> <scenarios>",
        about: "Tries positions and moves that you wrote down, and says what differs",
        options: &[],
    },
    Command {
        name: "compare",
        takes: "<file> <other file>",
        about: "Finds out whether two files play the same game",
        options: &[
            "games",
            "seed",
            "work",
            "pieces",
            "places",
            "players",
            "ignore-hands",
            "option",
            "ruleset",
            "option2",
            "ruleset2",
        ],
    },
    Command {
        name: "picture",
        takes: "<file> <out.svg or out.png>",
        about: "Draws the opening, or the position after some steps",
        options: &["steps", "option", "ruleset"],
    },
    Command {
        name: "rule",
        takes: "<name>",
        about: "Shows every form of a rule, or the text of a ready-made definition",
        options: &[],
    },
];

/// An option of a command.
struct Flag {
    name: &'static str,
    /// What it takes, if anything.
    takes: &'static str,
    about: &'static str,
}

const FLAGS: &[Flag] = &[
    Flag { name: "json", takes: "", about: "Answer with JSON, for programs" },
    Flag {
        name: "with",
        takes: "FILE",
        about: "Also use the definitions (.def) or the game (.lud) in this file",
    },
    Flag { name: "option", takes: "HEADING/ITEM", about: "Choose an option of the game" },
    Flag { name: "ruleset", takes: "NAME", about: "Choose a ruleset of the game" },
    Flag { name: "option2", takes: "HEADING/ITEM", about: "Choose an option of the other game" },
    Flag { name: "ruleset2", takes: "NAME", about: "Choose a ruleset of the other game" },
    Flag { name: "all-options", takes: "", about: "Also play with each option and ruleset" },
    Flag {
        name: "games",
        takes: "N",
        about: "How many games to play at random (100, or 20 in compare)",
    },
    Flag { name: "computer", takes: "N", about: "How many games the computer plays (2)" },
    Flag {
        name: "seed",
        takes: "N",
        about: "Decides all chance, so that a run can be repeated (1)",
    },
    Flag {
        name: "work",
        takes: "N",
        about: "How much work to allow, in millions of small steps (800, or 1500 in compare)",
    },
    Flag {
        name: "steps",
        takes: "\"STEP; STEP\"",
        about: "Go to a position first, with the steps of a scenario",
    },
    Flag {
        name: "pieces",
        takes: "A=B,...",
        about: "Pieces of the first file and those of the other that stand for them",
    },
    Flag {
        name: "places",
        takes: "A1=B2,...",
        about: "Places of the first file and those of the other that stand for them",
    },
    Flag {
        name: "players",
        takes: "2,1,...",
        about: "The players of the other file, in the order of the first",
    },
    Flag { name: "ignore-hands", takes: "", about: "Do not compare what is in hands" },
];

/// A command line that was understood.
#[derive(Debug)]
struct Request {
    command: &'static str,
    files: Vec<String>,
    flags: BTreeMap<&'static str, Vec<String>>,
}

/// Something that ends a command early.
enum Failure {
    /// The command line, or something else that the author gave, does not make sense.
    Usage(String),
    /// The file has mistakes.
    Mistakes(Vec<Finding>),
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::Usage(message)
    }
}

/// The overview of all commands, or everything about one.
fn help(name: Option<&str>) -> String {
    let mut out = String::new();
    let flag = |out: &mut String, flag: &Flag| {
        let _ = writeln!(out, "  {:<24} {}", format!("--{} {}", flag.name, flag.takes), flag.about);
    };
    if let Some(command) = COMMANDS.iter().find(|command| Some(command.name) == name) {
        let _ = writeln!(out, "{} {}\n  {}\n", command.name, command.takes, command.about);
        let is_general = |flag: &Flag| flag.name == "json" || flag.name == "with";
        FLAGS
            .iter()
            .filter(|flag| is_general(flag) || command.options.contains(&flag.name))
            .for_each(|found| flag(&mut out, found));
        if command.name == "test" {
            let _ = write!(out, "\n{SCENARIOS}");
        }
        return out;
    }
    out.push_str("Commands:\n");
    for Command { name, takes, about, .. } in COMMANDS {
        let _ = writeln!(out, "  {name} {takes}\n      {about}");
    }
    out.push_str("\nhelp <command> lists the options of a command. All of them know these:\n");
    FLAGS.iter().take(2).for_each(|found| flag(&mut out, found));
    out
}

/// Reads a command line.
fn request(args: &[String]) -> Result<Request, String> {
    let (name, rest) = args.split_first().ok_or_else(|| help(None))?;
    let Some(command) = COMMANDS.iter().find(|command| command.name == name) else {
        let meant = nearest(name, COMMANDS.iter().map(|command| command.name));
        let meant = meant.map_or(String::new(), |meant| format!(" Did you mean {meant}?"));
        return Err(format!("There is no command {name}.{meant}\n\n{}", help(None)));
    };
    let mut request = Request { command: command.name, files: vec![], flags: BTreeMap::new() };
    let mut rest = rest.iter();
    while let Some(arg) = rest.next() {
        let Some(written) = arg.strip_prefix("--") else {
            request.files.push(arg.clone());
            continue;
        };
        let (written, given) = match written.split_once('=') {
            Some((written, value)) => (written, Some(value.to_owned())),
            None => (written, None),
        };
        let known = |flag: &&Flag| {
            ["json", "with"].contains(&flag.name) || command.options.contains(&flag.name)
        };
        let Some(flag) = FLAGS.iter().filter(known).find(|flag| flag.name == written) else {
            let names = FLAGS.iter().filter(known).map(|flag| flag.name);
            let meant = nearest(written, names).map(|meant| format!(" Did you mean --{meant}?"));
            let meant = meant.unwrap_or_default();
            return Err(format!(
                "{name} has no option --{written}.{meant}\n\n{}",
                help(Some(name))
            ));
        };
        let value = match (flag.takes, given) {
            ("", _) => String::new(),
            (_, Some(value)) => value,
            (takes, None) => {
                rest.next().cloned().ok_or_else(|| format!("--{written} needs {takes} after it"))?
            }
        };
        request.flags.entry(flag.name).or_default().push(value);
    }
    let wanted = command.takes.split("> ").count();
    if request.files.len() != wanted {
        return Err(format!("Usage: {name} {}\n\n{}", command.takes, help(Some(name))));
    }
    Ok(request)
}

/// The files that a command needs, by the names on the command line.
pub fn needs(args: &[String]) -> Vec<String> {
    let Ok(request) = request(args) else { return vec![] };
    let count = match request.command {
        "rule" => 0,
        "compare" | "test" => 2,
        _ => 1,
    };
    let given = request.files.iter().take(count);
    given.chain(request.flags.get("with").into_iter().flatten()).cloned().collect()
}

/// Runs a command with the content of the files that it needs.
pub fn run(args: &[String], files: &BTreeMap<String, String>, library: &Library) -> Answer {
    if let Some("help" | "--help" | "-h") = args.first().map(String::as_str) {
        return Answer { text: help(args.get(1).map(String::as_str)), ..Answer::default() };
    }
    let request = match request(args) {
        Ok(request) => request,
        Err(text) => return Answer { text, code: 2, file: None },
    };
    let is_json = request.has("json");
    match (Desk { request, files, library: library.clone() }).run() {
        Ok(answer) => answer,
        Err(Failure::Usage(message)) => {
            let message = sentence(&message);
            let text =
                if is_json { shown(&json!({ "problem": message.trim_end() })) } else { message };
            Answer { text, code: 2, file: None }
        }
        Err(Failure::Mistakes(findings)) => {
            let text = if is_json {
                shown(&json!({ "ok": false, "findings": findings }))
            } else {
                listed(&findings)
            };
            Answer { text, code: 1, file: None }
        }
    }
}

impl Request {
    fn has(&self, flag: &str) -> bool {
        self.flags.contains_key(flag)
    }

    fn all(&self, flag: &str) -> &[String] {
        self.flags.get(flag).map_or(&[], Vec::as_slice)
    }

    fn number(&self, flag: &str, usual: u64) -> Result<u64, String> {
        self.all(flag).last().map_or(Ok(usual), |value| {
            value.parse().map_err(|_| format!("--{flag} needs a whole number, not {value}"))
        })
    }

    /// Pairs such as `A=B,C=D`.
    fn pairs(&self, flag: &str) -> Result<Vec<(String, String)>, String> {
        let written = self.all(flag).iter().flat_map(|value| value.split(','));
        let pair = |pair: &str| {
            let (one, other) = pair.split_once('=')?;
            Some((one.trim().to_owned(), other.trim().to_owned()))
        };
        written
            .map(|text| pair(text).ok_or_else(|| format!("--{flag} needs pairs such as A=B")))
            .collect()
    }
}

/// A command at work.
struct Desk<'a> {
    request: Request,
    files: &'a BTreeMap<String, String>,
    library: Library,
}

impl Desk<'_> {
    fn run(mut self) -> Result<Answer, Failure> {
        for name in self.request.all("with").to_vec() {
            let content = self.files.get(&name).ok_or_else(|| missing(&name))?;
            let short = file_name(&name);
            if let Some(game) = short.strip_suffix(".lud") {
                self.library.add_game(game, content);
            } else {
                let added = self.library.add_definition(short, content);
                added.map_err(|e| format!("{name}: {e}"))?;
            }
        }
        match self.request.command {
            "try" => self.try_out(),
            "read" => self.read_only(),
            "describe" => self.describe(),
            "expand" => self.expand(),
            "moves" => self.moves(),
            "test" => self.test(),
            "compare" => self.compare(),
            "picture" => self.picture(),
            _ => self.rule(),
        }
    }

    fn content(&self, name: &str) -> Result<&str, String> {
        self.files.get(name).map(String::as_str).ok_or_else(|| missing(name))
    }

    fn source(&self, file: usize) -> Result<Source<'_>, String> {
        let name = &self.request.files[file];
        Ok(Source { name: file_name(name), text: self.content(name)? })
    }

    /// What can be chosen in a file. Nothing if that cannot be read either.
    fn menu(&self, file: usize) -> Result<Menu, String> {
        let budget = Budget::new(READING, CancelFlag::new());
        Ok(text::menu(self.source(file)?, &budget).unwrap_or_default())
    }

    /// What the command line chooses among the options of a file.
    fn selection(&self, file: usize) -> Result<Selection, String> {
        let flags = if file == 0 { ("option", "ruleset") } else { ("option2", "ruleset2") };
        let ruleset = self.request.all(flags.1).last().map(String::as_str);
        let options = self.request.all(flags.0);
        if options.is_empty() && ruleset.is_none() {
            return Ok(Selection::default());
        }
        scenario::selection(&self.menu(file)?, options, ruleset)
    }

    fn reading(&self, file: usize, chosen: &Selection) -> Result<Reading, String> {
        let budget = Budget::new(READING, CancelFlag::new());
        Ok(read(self.source(file)?, chosen, &self.library, &budget))
    }

    /// A file that can be played, with the warnings about it.
    fn game(&self, file: usize) -> Result<(Read, Reading), Failure> {
        let mut reading = self.reading(file, &self.selection(file)?)?;
        match reading.game.take() {
            Some(game) => Ok((game, reading)),
            None => Err(Failure::Mistakes(reading.findings)),
        }
    }

    /// Answers in the form that was asked for.
    fn answer(&self, value: &Value, text: String, is_fine: bool) -> Answer {
        let text = if self.request.has("json") { shown(value) } else { text };
        Answer { text, code: u8::from(!is_fine), file: None }
    }

    fn read_only(&self) -> Result<Answer, Failure> {
        let (game, reading) = self.game(0)?;
        let findings = &reading.findings;
        let name = &game.loaded.name;
        let text = format!("{}{name} can be read and played.\n", listed(findings));
        Ok(self.answer(&json!({ "ok": true, "name": name, "findings": findings }), text, true))
    }

    fn describe(&self) -> Result<Answer, Failure> {
        let (game, reading) = self.game(0)?;
        let findings = &reading.findings;
        let meaning = self.meaning(&game)?;
        let text = format!("{}{meaning}", listed(findings));
        Ok(self.answer(
            &json!({ "ok": true, "findings": findings, "meaning": meaning }),
            text,
            true,
        ))
    }

    fn meaning(&self, game: &Read) -> Result<meaning::Meaning, String> {
        let budget = Budget::new(READING, CancelFlag::new());
        meaning(game, &budget).map_err(|e| format!("The game cannot be started: {e}"))
    }

    fn expand(&self) -> Result<Answer, Failure> {
        let chosen = self.selection(0)?;
        let budget = Budget::new(READING, CancelFlag::new());
        let expanded = text::expand_anyway(self.source(0)?, &chosen, &self.library, &budget);
        let Ok((expanded, _)) = expanded else {
            return Err(Failure::Mistakes(self.reading(0, &chosen)?.findings));
        };
        let text = format!("{}\n", expanded.game.as_str().trim_end());
        Ok(self.answer(&json!({ "text": text }), text.clone(), true))
    }

    /// The game after the steps on the command line.
    fn arrive<'g>(&self, game: &'g Read, budget: &Budget) -> Result<Playing<'g>, String> {
        let steps = self.request.all("steps").join(";");
        scenario::arrive(&game.loaded, &steps, budget)
    }

    fn moves(&self) -> Result<Answer, Failure> {
        let (game, _) = self.game(0)?;
        let budget = Budget::new(READING, CancelFlag::new());
        let now = self.arrive(&game, &budget)?;
        let moves = described(&now, &budget);
        let names = now.names();
        let status = names.words.status(&now.movers(), now.trial.standing(), None);
        let position = position::in_words(names, now.trial.play());
        let mut text = format!("{status}\nPosition: {position}\n{} legal moves\n", moves.len());
        for Described { route, words, .. } in &moves {
            let _ = writeln!(text, "  {route:<10} {words}");
        }
        let value = json!({
            "status": status,
            "over": now.trial.is_over(),
            "position": position,
            "setup": scenario::setup(&now),
            "moves": moves,
        });
        Ok(self.answer(&value, text, true))
    }

    fn picture(&self) -> Result<Answer, Failure> {
        let (game, _) = self.game(0)?;
        let budget = Budget::new(READING, CancelFlag::new());
        let now = self.arrive(&game, &budget)?;
        let scene = picture::scene(&game.loaded, &now);
        let file = &self.request.files[1];
        let content = match file.rsplit_once('.').map(|(_, kind)| kind.to_lowercase()).as_deref() {
            Some("svg") => picture::svg(&scene).into_bytes(),
            Some("png") => picture::png(&scene),
            _ => {
                return Err("The picture has to be a file that ends in .svg or .png"
                    .to_owned()
                    .into());
            }
        };
        let text = format!("The picture is in {file}\n");
        let answer = self.answer(&json!({ "file": file }), text, true);
        Ok(Answer { file: Some((file.clone(), content)), ..answer })
    }

    fn plan(&self) -> Result<Plan, String> {
        let usual = Plan::default();
        let number = |flag: &str, usual: usize| {
            let number = self.request.number(flag, usual as u64)?;
            Ok::<_, String>(usize::try_from(number.min(1_000_000)).unwrap_or(usual))
        };
        Ok(Plan {
            random: number("games", usual.random)?,
            computer: number("computer", usual.computer)?,
            seed: self.request.number("seed", usual.seed)?,
            work: self.request.number("work", usual.work / 1_000_000)?.saturating_mul(1_000_000),
        })
    }

    fn try_out(&self) -> Result<Answer, Failure> {
        let plan = self.plan()?;
        let (game, reading) = self.game(0)?;
        let findings = &reading.findings;
        let meaning = self.meaning(&game)?;
        let budget = Budget::new(READING, CancelFlag::new());
        let start = scenario::arrive(&game.loaded, "", &budget)?;
        let first = described(&start, &budget);
        let random = games::at_random(&game.loaded, plan);
        let computer =
            (plan.computer > 0).then(|| games::by_computer(&game.loaded, plan)).flatten();
        let is_puzzle = game.loaded.game.games().any(position::is_puzzle);
        let solutions = is_puzzle.then(|| puzzle::solve(&game.loaded, plan.work));
        let unused = coverage::unused(&game, self.source(0)?.name);
        let variants =
            if self.request.has("all-options") { self.variants(plan, &unused)? } else { vec![] };
        let is_fine = variants.iter().all(|variant| variant.random.is_some());
        let value = json!({
            "ok": is_fine,
            "findings": findings,
            "meaning": meaning,
            "moves": first,
            "random": random,
            "computer": computer,
            "solutions": solutions,
            "unused": unused,
            "variants": variants,
        });
        let mut text = format!("{}{meaning}\n", listed(findings));
        let _ = writeln!(text, "Moves at the start: {}", summary(&first));
        let _ = write!(text, "\n{} at random:\n{random}", counted(random.games));
        match (&computer, &solutions) {
            (Some(computer), _) => {
                _ = write!(text, "\n{} by the computer:\n{computer}", counted(computer.games))
            }
            (None, Some(solutions)) => _ = write!(text, "\n{solutions}"),
            _ if plan.computer > 0 => {
                text.push_str("\nThe computer opponent cannot play this game.\n");
            }
            _ => {}
        }
        match unused.as_slice() {
            [] => text.push_str("\nEvery rule came into effect in these games.\n"),
            unused => {
                text.push_str(
                    "\nThese rules never came into effect in these games. Each is either rare or a \
                     mistake:\n",
                );
                unused.iter().take(LISTED).for_each(|rule| _ = writeln!(text, "  {rule}"));
                if let Some(more @ 1..) = unused.len().checked_sub(LISTED) {
                    let _ = writeln!(text, "  and {more} more, which --json lists");
                }
            }
        }
        if !variants.is_empty() {
            text.push_str("\nWith other options:\n");
            variants.iter().for_each(|variant| _ = write!(text, "{variant}"));
        }
        Ok(self.answer(&value, text, is_fine))
    }

    /// Plays with each option and each ruleset that is not the usual one.
    fn variants(&self, plan: Plan, usual: &[Unused]) -> Result<Vec<Variant>, String> {
        let menu = self.menu(0)?;
        let plan = Plan { random: plan.random.min(WITH_OPTION), computer: 0, ..plan };
        let options = menu.options.iter().flat_map(|group| {
            let others = group.items.iter().enumerate().filter(|(item, _)| *item != group.default);
            others.map(|(_, item)| (item.id.clone(), vec![item.id.clone()], None))
        });
        let rulesets = menu.rulesets.iter().enumerate();
        let rulesets = rulesets.filter(|(_, ruleset)| !ruleset.options.is_empty());
        let rulesets = rulesets.map(|(number, r)| (r.name.clone(), vec![], Some(number)));
        let known: BTreeSet<_> = usual.iter().map(|rule| (rule.line, rule.column)).collect();
        let mut variants = vec![];
        for (name, options, ruleset) in options.chain(rulesets) {
            let reading = self.reading(0, &Selection { options, ruleset })?;
            let random = reading.game.as_ref().map(|game| games::at_random(&game.loaded, plan));
            let mut unused = match &reading.game {
                Some(game) => coverage::unused(game, self.source(0)?.name),
                None => vec![],
            };
            unused.retain(|rule| !known.contains(&(rule.line, rule.column)));
            variants.push(Variant { name, findings: reading.findings, random, unused });
        }
        Ok(variants)
    }

    fn test(&self) -> Result<Answer, Failure> {
        let file = &self.request.files[1];
        let scenarios = scenario::parse(self.content(file)?)
            .map_err(|(line, message)| format!("{file}, line {line}: {message}"))?;
        let menu = self.menu(0)?;
        let mut games: Vec<(Selection, Read)> = vec![];
        let mut outcomes = vec![];
        for scenario in &scenarios {
            let ruleset = scenario.ruleset.as_deref();
            let chosen = scenario::selection(&menu, &scenario.options, ruleset)
                .map_err(|message| format!("{file}, line {}: {message}", scenario.line))?;
            let known = games.iter().position(|(selection, _)| *selection == chosen);
            let known = match known {
                Some(known) => known,
                None => {
                    let mut reading = self.reading(0, &chosen)?;
                    let Some(game) = reading.game.take() else {
                        return Err(Failure::Mistakes(reading.findings));
                    };
                    games.push((chosen, game));
                    games.len() - 1
                }
            };
            outcomes.push(scenario::run(scenario, &games[known].1.loaded));
        }
        let failed = outcomes.iter().filter(|outcome| !outcome.failures.is_empty()).count();
        let mut text: String = outcomes.iter().map(ToString::to_string).collect();
        let _ = match failed {
            0 => writeln!(text, "\nAll {} scenarios went as expected.", outcomes.len()),
            _ => writeln!(text, "\n{failed} of {} scenarios went differently.", outcomes.len()),
        };
        Ok(self.answer(&json!({ "ok": failed == 0, "scenarios": outcomes }), text, failed == 0))
    }

    fn compare(&self) -> Result<Answer, Failure> {
        let usual = Settings::default();
        let players = self.request.all("players").iter().flat_map(|players| players.split(','));
        let players = players.map(|player| {
            let number = player.trim().trim_start_matches(['P', 'p']).parse::<i32>().ok();
            number.filter(|&number| number > 0).ok_or("--players needs numbers such as 2,1")
        });
        let games = self.request.number("games", usual.games as u64)?;
        let work = self.request.number("work", usual.work / 1_000_000)?;
        let settings = Settings {
            games: usize::try_from(games).unwrap_or(usual.games),
            seed: self.request.number("seed", usual.seed)?,
            work: work.saturating_mul(1_000_000),
            pieces: self.request.pairs("pieces")?,
            places: self.request.pairs("places")?,
            players: players.collect::<Result<_, _>>().map_err(str::to_owned)?,
            ignore_hands: self.request.has("ignore-hands"),
        };
        let ((first, _), (second, _)) = (self.game(0)?, self.game(1)?);
        let found = compare::compare(&first.loaded, &second.loaded, &settings)?;
        let mut value = serde_json::to_value(&found).unwrap_or_default();
        let mut text = found.to_string();
        if found.difference.is_none() {
            // What a rule does that never came into effect was not compared.
            let unused = [
                coverage::untested(&first, self.source(0)?.name),
                coverage::untested(&second, self.source(1)?.name),
            ];
            if unused.iter().any(|rules| !rules.is_empty()) {
                text.push_str(
                    "\nThese rules never came into effect, or never went the other way, so a difference in \
                     them would not show:\n",
                );
            }
            for (rules, file) in unused.iter().zip(&self.request.files) {
                for rule in rules.iter().take(12) {
                    let _ = writeln!(text, "  {file}, {rule}");
                }
                if rules.len() > 12 {
                    let _ = writeln!(text, "  and {} more in {file}", rules.len() - 12);
                }
            }
            value["unused"] = json!(unused);
        }
        Ok(self.answer(&value, text, found.same))
    }

    /// Shows a rule of the language or a ready-made definition.
    fn rule(&self) -> Result<Answer, Failure> {
        let name = self.request.files[0].trim_matches(['(', ')', '"', ' ']);
        let definition = self.library.definitions().find(|found| found.name == name);
        let rule = forms::rule(name);
        if let Some(found) = definition {
            let (file, text) = (found.file, found.content.trim());
            let takes = found.takes;
            let value = json!({ "definition": name, "file": file, "takes": takes, "text": text });
            let count = if takes == 1 { "argument" } else { "arguments" };
            let told = format!(
                "\"{name}\" is a ready-made definition of Ludii that takes {takes} {count} \
                 ({file}):\n\n{text}\n"
            );
            return Ok(self.answer(&value, told, true));
        }
        let words = forms::words(name);
        match rule {
            Ok(rule) => {
                let value = serde_json::to_value(&rule).unwrap_or_default();
                Ok(self.answer(&value, rule.to_string(), true))
            }
            Err(_) if !words.is_empty() => {
                let told: Vec<String> = words.iter().map(ToString::to_string).collect();
                Ok(self.answer(&json!({ "name": name, "words": words }), told.join("\n"), true))
            }
            Err(meant) => {
                let known = self.library.definitions().map(|found| found.name);
                let meant = meant.or_else(|| nearest(name, known).map(str::to_owned));
                let meant = meant.map_or(String::new(), |meant| format!(" Did you mean {meant}?"));
                Err(format!("There is neither a rule nor a definition called {name}.{meant}")
                    .into())
            }
        }
    }
}

/// How the game plays with one option or ruleset chosen.
#[derive(Debug, Serialize)]
struct Variant {
    name: String,
    findings: Vec<Finding>,
    random: Option<Results>,
    /// Rules that did not come into effect, besides those that did not without this choice either.
    unused: Vec<Unused>,
}

impl fmt::Display for Variant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.random {
            Some(random) => {
                writeln!(f, "  {}: {}, {}", self.name, counted(random.games), random.in_short())?
            }
            None => writeln!(f, "  {}: CANNOT BE PLAYED", self.name)?,
        }
        let errors = self.findings.iter().filter(|finding| finding.level == Level::Error);
        for finding in errors {
            writeln!(f, "    {}", finding.to_string().trim_end().replace('\n', "\n    "))?;
        }
        self.unused.iter().try_for_each(|rule| writeln!(f, "    not used: {rule}"))
    }
}

/// A legal move.
#[derive(Debug, Serialize)]
struct Described {
    /// How scenarios write it.
    route: String,
    /// Who makes it, by number.
    player: i32,
    /// What it does.
    words: String,
}

fn described(now: &Playing<'_>, budget: &Budget) -> Vec<Described> {
    let names = now.names();
    let describe = |m| Described {
        route: names.route(m),
        player: m.mover,
        words: scenario::words_of(now, names, m, budget),
    };
    now.legal().iter().map(describe).collect()
}

/// The routes of some moves, each once, with how many moves there are.
fn summary(moves: &[Described]) -> String {
    let mut routes: Vec<&str> = vec![];
    for found in moves {
        if !routes.contains(&found.route.as_str()) {
            routes.push(&found.route);
        }
    }
    let more = routes.len().saturating_sub(LISTED);
    routes.truncate(LISTED);
    let more = if more > 0 { format!(" and {more} more") } else { String::new() };
    format!("{}\n  {}{more}", moves.len(), routes.join(" "))
}

/// The findings, each on lines of its own, and how many of them are errors.
fn listed(findings: &[Finding]) -> String {
    let mut text: String = findings.iter().map(|finding| format!("{finding}\n")).collect();
    let errors = findings.iter().filter(|finding| finding.level == Level::Error).count();
    let _ = match errors {
        0 => Ok(()),
        1 => writeln!(text, "1 mistake"),
        _ => writeln!(text, "{errors} mistakes"),
    };
    text
}

fn shown(value: &Value) -> String {
    format!("{value:#}\n")
}

/// A message with a capital at its start.
fn sentence(message: &str) -> String {
    // A message can start with the name of a file, which has to stay as it is.
    if message.split(' ').next().is_some_and(|word| word.contains(['.', '/'])) {
        return format!("{message}\n");
    }
    let mut letters = message.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).chain(['\n']).collect()
}

fn counted(games: usize) -> String {
    format!("{games} game{}", if games == 1 { "" } else { "s" })
}

fn missing(file: &str) -> String {
    format!("There is no file {file}")
}

/// The last part of a path.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}
