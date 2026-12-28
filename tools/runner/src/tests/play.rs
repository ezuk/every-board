//! Plays one recording through the commands that an app sends, and judges it.

use std::collections::HashSet;

use ludii_app::engine::{Engine, PROTOCOL};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Case, Turn};
use crate::reference;
use crate::touch::Step;

/// How one recording went. It is one line of a report.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Outcome {
    pub(super) game: String,
    pub(super) recording: String,
    #[serde(rename = "match")]
    pub(super) matches: bool,
    pub(super) touch: bool,
    pub(super) display: bool,
    /// The first thing that went wrong, or nothing.
    pub(super) problem: String,
    /// The digest of every view that the engine sent, one after another. The apps leave it out.
    #[serde(default)]
    pub(super) views: String,
}

impl Outcome {
    fn passed(case: &Case) -> Self {
        Self {
            game: case.game.clone(),
            recording: case.recording.clone(),
            matches: true,
            touch: true,
            display: true,
            problem: String::new(),
            views: String::new(),
        }
    }

    /// The outcome of a recording that ended the engine.
    pub(super) fn crashed(case: &Case, problem: &str) -> Self {
        let problem = problem.to_owned();
        Self { matches: false, touch: false, display: false, problem, ..Self::passed(case) }
    }

    pub(super) fn has_passed(&self) -> bool {
        self.matches && self.touch && self.display
    }

    fn note(&mut self, problem: impl Into<String>) {
        if self.problem.is_empty() {
            self.problem = problem.into();
        }
    }
}

/// What an app keeps of the scenes it has been sent, which is what it needs to paint the next.
#[derive(Default)]
struct Kept {
    drawings: HashSet<String>,
    backdrops: HashSet<usize>,
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// Whether something has a position that can be painted.
fn is_placed(value: &Value) -> bool {
    value["at"]["x"].is_number() && value["at"]["y"].is_number()
}

impl Kept {
    /// Takes in a scene and says what could not be painted.
    fn paint(&mut self, scene: &Value) -> Result<(), String> {
        if scene["complete"] == true {
            *self = Self::default();
        }
        let names = list(&scene["drawings"]).iter().filter_map(|drawing| drawing["name"].as_str());
        self.drawings.extend(names.map(str::to_owned));
        let panels = list(&scene["panels"]);
        if panels.is_empty() {
            return Err("there is nothing to paint".into());
        }
        panels.iter().enumerate().try_for_each(|(number, panel)| self.paint_panel(number, panel))
    }

    fn paint_panel(&mut self, number: usize, panel: &Value) -> Result<(), String> {
        if !(panel["width"].is_number() && panel["height"].is_number()) {
            return Err(format!("panel {number} has no size"));
        }
        if panel["backdrop"].is_array() {
            self.backdrops.insert(number);
        }
        if !self.backdrops.contains(&number) {
            return Err(format!("panel {number} has no backdrop"));
        }
        for piece in list(&panel["pieces"]) {
            let name = piece["drawing"].as_str().unwrap_or_default();
            if !self.drawings.contains(name) {
                return Err(format!("there is no drawing \"{name}\""));
            }
            if !is_placed(piece) {
                return Err(format!("the piece \"{name}\" is nowhere"));
            }
        }
        let nameless = |spot: &Value| spot["label"].as_str().is_none_or(str::is_empty);
        if list(&panel["spots"]).iter().any(|spot| !is_placed(spot) || nameless(spot)) {
            return Err(format!("a spot of panel {number} has no place or label"));
        }
        Ok(())
    }
}

/// One game being tested in the engine.
struct Table<'a> {
    engine: &'a mut Engine,
    requests: u32,
    session: Value,
    view: Value,
    kept: Kept,
    /// Whether to drop the first drawings that arrive, to show that it is noticed.
    lose_drawings: bool,
    outcome: Outcome,
}

/// Plays one recording in the engine and judges it.
pub(super) fn play(engine: &mut Engine, case: &Case, lose_drawings: bool) -> Outcome {
    let mut table = Table {
        engine,
        requests: 0,
        session: Value::Null,
        view: Value::Null,
        kept: Kept::default(),
        lose_drawings,
        outcome: Outcome::passed(case),
    };
    let played = table.play(case);
    let closed = table.close();
    if let Err(problem) = played.and(closed) {
        // A recording that stops early has been shown, matched and touched no further.
        (table.outcome.matches, table.outcome.touch) = (false, false);
        table.outcome.display &= !table.view.is_null();
        table.outcome.note(problem);
    }
    table.outcome
}

impl Table<'_> {
    fn play(&mut self, case: &Case) -> Result<(), String> {
        let game = json!({"pack": case.game});
        let Case { options, ruleset, chance, .. } = case;
        let command =
            json!({"game": game, "options": options, "ruleset": ruleset, "chance": chance});
        self.show("open", command)?;
        self.compare(&case.start, "the opening")?;
        for (number, turn) in case.turns.iter().enumerate() {
            self.turn(number + 1, turn).map_err(|e| format!("move {}: {e}", number + 1))?;
        }
        if let Some(problem) = &case.problem {
            return Err(problem.clone());
        }
        let status = self.view["status"].as_str().unwrap_or_default();
        if self.view["over"] != case.end.over || status != case.end.status {
            let problem = format!("ends with \"{status}\", expected \"{}\"", case.end.status);
            self.outcome.matches = false;
            self.outcome.note(problem);
        }
        Ok(())
    }

    /// Ends the session, if one was opened.
    fn close(&mut self) -> Result<(), String> {
        if self.session.is_null() {
            return Ok(());
        }
        self.ask("close", json!({"session": self.session})).map(drop)
    }

    fn turn(&mut self, number: usize, turn: &Turn) -> Result<(), String> {
        turn.steps.iter().try_for_each(|&step| self.step(step))?;
        if self.view["decisions"] != number {
            return Err("the touches did not make one move".into());
        }
        self.compare(&turn.digest, &format!("move {number}"))
    }

    /// Does one step of a turn.
    fn step(&mut self, step: Step) -> Result<(), String> {
        if !self.view["passTo"].is_null() {
            self.show("look", json!({"session": self.session}))?;
        }
        match step {
            Step::Touch(panel, x, y) => {
                self.show("touch", json!({"session": self.session, "panel": panel, "x": x, "y": y}))
            }
            Step::Choose(choice) => {
                if !list(&self.view["choices"]).iter().any(|c| c["number"] == choice) {
                    return Err(format!("choice {choice} is not offered"));
                }
                self.show("play", json!({"session": self.session, "choice": choice}))
            }
        }
    }

    /// Compares the digest of the session. The first half stands for the move that was made, which
    /// is another one if the touches went wrong.
    fn compare(&mut self, wanted: &str, when: &str) -> Result<(), String> {
        let result = self.ask("digest", json!({"session": self.session}))?;
        let digest = result["digest"].as_str().unwrap_or_default();
        if digest.get(..8) != wanted.get(..8) {
            self.outcome.touch = false;
            self.outcome.note(format!("{when}: another move was made"));
        }
        if digest != wanted {
            self.outcome.matches = false;
            self.outcome.note(format!("{when}: the position has another digest"));
        }
        Ok(())
    }

    /// Sends a command and returns its result, or the message of its error.
    fn ask(&mut self, op: &str, mut command: Value) -> Result<Value, String> {
        self.requests += 1;
        command["v"] = PROTOCOL.into();
        command["request"] = self.requests.into();
        command["op"] = op.into();
        let answer = self.engine.answer(&command.to_string());
        if let Some(at) = answer.find("\"view\":") {
            let views = format!("{}{}", self.outcome.views, &answer[at..]);
            self.outcome.views = reference::digest(views.as_bytes());
        }
        let mut answer: Value = serde_json::from_str(&answer).map_err(|e| e.to_string())?;
        if answer["ok"] == true {
            return Ok(answer["result"].take());
        }
        let message = answer["error"]["message"].as_str().unwrap_or("no answer");
        Err(format!("{op}: {message}"))
    }

    /// Sends a command that gives a new view, and paints it.
    fn show(&mut self, op: &str, command: Value) -> Result<(), String> {
        let mut result = self.ask(op, command)?;
        self.session = result["session"].take();
        self.view = result["view"].take();
        let drawings = &mut self.view["scene"]["drawings"];
        if self.lose_drawings && !list(drawings).is_empty() {
            *drawings = json!([]);
            self.lose_drawings = false;
        }
        if let Err(problem) = self.kept.paint(&self.view["scene"]) {
            self.outcome.display = false;
            self.outcome.note(problem);
        }
        Ok(())
    }
}
