//! Puts rules into words. A rule is told only if every part of it is understood.

use ludii_core::language::{Arg, Call};

/// The nouns of one game.
#[derive(Clone, Debug)]
pub(crate) struct Terms {
    /// What one place of the board is called.
    pub(crate) place: &'static str,
    /// Several of them.
    pub(crate) places: &'static str,
    /// Whether the places are squares in rows and columns.
    pub(crate) square: bool,
    /// How many play.
    pub(crate) players: i32,
    /// What each player is called, the first player first.
    pub(crate) names: Vec<String>,
}

impl Terms {
    /// Whoever moves after the player who has just moved.
    fn other(&self) -> &'static str {
        if self.players == 2 { "your opponent" } else { "the player after you" }
    }

    fn name(&self, player: usize) -> Option<&str> {
        self.names.get(player.checked_sub(1)?).map(String::as_str)
    }
}

/// Sites that a sentence speaks of, to be ringed on the board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Area {
    /// Whether they are those of the player who moves next.
    pub(crate) next: bool,
    /// The author's name for them, if the rule gives one.
    pub(crate) name: Option<String>,
}

/// Who a result is for and what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Result_ {
    /// The player who has just moved wins.
    MoverWins,
    /// Someone else wins or the mover loses.
    MoverLoses,
    Draw,
    /// Decided by counting, or anything else.
    Other,
}

/// One way for the game to end.
#[derive(Clone, Debug)]
pub(crate) struct Ending {
    /// A whole sentence, if the rule is understood.
    pub(crate) words: Option<String>,
    pub(crate) result: Result_,
    pub(crate) area: Option<Area>,
    /// Whether it is decided by counting.
    pub(crate) counted: bool,
    /// Whether the sentence leaves out other cases in which the rule applies.
    pub(crate) partial: bool,
}

/// How one kind of piece moves.
#[derive(Clone, Debug, Default)]
pub(crate) struct Movement {
    /// The name of the piece as the rules give it.
    pub(crate) piece: String,
    /// The player, if only one player's pieces move so.
    pub(crate) owner: Option<usize>,
    /// Sentences that are each true by themselves.
    pub(crate) ways: Vec<String>,
    /// Whether it can also do things that are not told.
    pub(crate) more: bool,
}

/// What the rules of a game say, as far as it can be told.
#[derive(Clone, Debug, Default)]
pub(crate) struct Told {
    pub(crate) endings: Vec<Ending>,
    pub(crate) movements: Vec<Movement>,
    /// The first player list of a `(priority ...)` only takes pieces.
    pub(crate) must_take: bool,
    pub(crate) sows: bool,
    pub(crate) adds: bool,
}

/// Reads the rules of a game.
pub(crate) fn read(game: &Call, terms: &Terms) -> Told {
    let mut told = Told::default();
    game.visit(&mut |call| match call.path() {
        "rules.end.End" => {
            let one = call.peek("endRule").calls();
            let many = call.peek("endRules").calls();
            for rule in one.chain(many) {
                let ending = ending(rule, terms);
                if !told.endings.iter().any(|other| same(other, &ending)) {
                    told.endings.push(ending);
                }
            }
        }
        "equipment.component.Piece" => {
            if let (Arg::Text(name), Some(generator)) =
                (call.peek("name"), call.peek("generator").call())
            {
                let owner = owner(call.peek("role"));
                add(&mut told.movements, name, owner, generator, terms);
            }
        }
        "rules.play.moves.nonDecision.operators.foreach.ForEach" => {
            if let (Arg::Text(name), Some(moves)) =
                (call.peek("item"), call.peek("specificMoves").call())
            {
                add(&mut told.movements, name, owner(call.peek("role")), moves, terms);
            }
        }
        "rules.play.moves.nonDecision.effect.requirement.Priority" => {
            let first = call.peek("list").calls().next();
            told.must_take |= first.is_some_and(only_takes);
        }
        _ => {
            if call.name() == "Sow" {
                told.sows = true;
            }
        }
    });
    let mut adds = false;
    game.visit(&mut |call| {
        if call.path() == "rules.play.moves.decision.Move" && word(call.peek("moveType")) == "Add" {
            adds = true;
        }
    });
    told.adds = adds;
    told
}

fn same(a: &Ending, b: &Ending) -> bool {
    a.words.is_some() && a.words == b.words
}

fn owner(role: &Arg) -> Option<usize> {
    word(role).strip_prefix('P')?.parse().ok()
}

fn word(arg: &Arg) -> &str {
    match arg {
        Arg::Word(word) => word.name,
        _ => "",
    }
}

/// Whether nothing but these arguments is given.
fn only(call: &Call, names: &[&str]) -> bool {
    call.given().all(|(parameter, _)| names.contains(&parameter.name))
}

fn is(call: &Call, name: &str, word_name: &str, kind: &str) -> bool {
    call.name() == name && word(call.peek(kind)) == word_name
}

/// The call inside `(apply ...)`.
fn applied(effect: &Arg) -> Option<&Call> {
    let apply = effect.call().filter(|call| call.name() == "Apply")?;
    apply.peek("effect").call()
}

/// A sentence that starts with a capital and ends with a full stop.
fn sentence(mut text: String) -> String {
    if let Some(first) = text.chars().next() {
        let upper: String = first.to_uppercase().collect();
        text.replace_range(..first.len_utf8(), &upper);
    }
    text.push('.');
    text
}

fn ending(rule: &Call, terms: &Terms) -> Ending {
    let unknown =
        |result| Ending { words: None, result, area: None, counted: false, partial: false };
    match rule.path() {
        "rules.end.If" => {
            // Rules with cases of their own are not told.
            if !only(rule, &["test", "result"]) {
                return unknown(Result_::Other);
            }
            let Some(result) = rule.peek("result").call() else { return unknown(Result_::Other) };
            let test = rule.peek("test").call().and_then(|test| condition(test, terms));
            let partial = test.as_ref().is_some_and(|test| test.partial);
            if result.path() == "rules.end.ByScore" {
                let words = test.map(|test| {
                    let lowest = !matches!(result.peek("misere"), Arg::Missing);
                    let side = if lowest { "lower" } else { "higher" };
                    format!("when {}, the score is counted and the {side} score wins", test.words)
                });
                return Ending {
                    words: words.map(sentence),
                    result: Result_::Other,
                    area: None,
                    counted: true,
                    partial,
                };
            }
            if result.path() != "rules.end.Result" {
                return unknown(Result_::Other);
            }
            let (who, what) = (word(result.peek("who")), word(result.peek("result")));
            let other = terms.other();
            let (kind, lead) = match (who, what) {
                ("Mover", "Win") => (Result_::MoverWins, "you win".to_owned()),
                ("Mover", "Loss") => (Result_::MoverLoses, "you lose".to_owned()),
                ("Mover" | "All", "Draw") => (Result_::Draw, "it is a draw".to_owned()),
                ("Next", "Loss") if terms.players == 2 => (Result_::MoverWins, "you win".into()),
                ("Next", "Win") => (Result_::MoverLoses, format!("{other} wins")),
                (player, "Win" | "Loss") if owner_name(player, terms).is_some() => {
                    let name = owner_name(player, terms).unwrap_or_default();
                    let verb = if what == "Win" { "wins" } else { "loses" };
                    (Result_::Other, format!("{name} {verb}"))
                }
                _ => return unknown(Result_::Other),
            };
            let area = test.as_ref().and_then(|test| test.area.clone());
            let words = test.map(|test| sentence(format!("{lead} if {}", test.words)));
            Ending { words, result: kind, area, counted: false, partial }
        }
        _ => unknown(Result_::Other),
    }
}

fn owner_name<'a>(role: &str, terms: &'a Terms) -> Option<&'a str> {
    terms.name(role.strip_prefix('P')?.parse().ok()?)
}

/// What a condition says, after "if".
struct Clause {
    words: String,
    area: Option<Area>,
    partial: bool,
}

fn clause(words: impl Into<String>) -> Option<Clause> {
    Some(Clause { words: words.into(), area: None, partial: false })
}

/// Who a condition is about, as a subject, and the verb that goes with it.
fn subject<'a>(role: &str, terms: &'a Terms) -> Option<(&'a str, &'static str)> {
    match role {
        "Mover" => Some(("you", "have")),
        "Next" => Some((terms.other(), "has")),
        role => Some((owner_name(role, terms)?, "has")),
    }
}

fn condition(test: &Call, terms: &Terms) -> Option<Clause> {
    if let Some(clause) = checkmate(test, terms) {
        return Some(clause);
    }
    match test.path() {
        "functions.booleans.math.And" | "functions.booleans.math.Or" => {
            let all = test.name() == "And";
            let parts: Vec<&Call> = if only(test, &["a", "b"]) {
                [test.peek("a"), test.peek("b")].into_iter().filter_map(Arg::call).collect()
            } else {
                test.peek("list").calls().collect()
            };
            let count = parts.len();
            let parts: Vec<Clause> =
                parts.iter().filter_map(|part| condition(part, terms)).collect();
            // Of "and" every part has to be told, of "or" any one is true by itself.
            if parts.is_empty() || all && parts.len() < count {
                return None;
            }
            let partial = parts.len() < count || parts.iter().any(|part| part.partial);
            let area = parts.iter().find_map(|part| part.area.clone());
            let words = parts.iter().map(|part| part.words.as_str()).collect::<Vec<_>>();
            let joint = if all { " and " } else { ", or " };
            Some(Clause { words: words.join(joint), area, partial })
        }
        "functions.booleans.no.No" if only(test, &["noType", "playerFn"]) => {
            let role = word(test.peek("playerFn"));
            let (who, has) = subject(role, terms)?;
            match word(test.peek("noType")) {
                "Moves" if role == "Mover" => clause("you have no legal move when your turn comes"),
                "Moves" => clause(format!("{who} {has} no legal move left")),
                "Pieces" => clause(format!("{who} {has} no pieces left")),
                _ => None,
            }
        }
        "functions.booleans.no.No" if only(test, &["noType", "role"]) => {
            let (who, has) = subject(word(test.peek("role")), terms)?;
            match word(test.peek("noType")) {
                "Pieces" => clause(format!("{who} {has} no pieces left")),
                _ => None,
            }
        }
        "functions.booleans.all.All" if word(test.peek("allType")) == "Passed" => {
            clause("every player passes, one after another")
        }
        "functions.booleans.is.Is" => is_condition(test),
        path if path.starts_with("functions.booleans.math.") => comparison(test, terms),
        _ => None,
    }
}

fn is_condition(test: &Call) -> Option<Clause> {
    match word(test.peek("isType")) {
        "Line" if only(test, &["isType", "siteType", "length", "dirn", "exact"]) => {
            let Arg::Int(length) = *unwrapped(test.peek("length")) else { return None };
            let exact = matches!(test.peek("exact"), Arg::Bool(true));
            let way = match word(test.peek("dirn")) {
                "" | "Adjacent" | "All" => "",
                "Orthogonal" => ", not counting diagonals",
                "Diagonal" => " diagonally",
                _ => return None,
            };
            let count = if exact { "exactly " } else { "" };
            clause(format!("you make a line of {count}{length} of your pieces{way}"))
        }
        "Loop" if only(test, &["isType", "siteType"]) => clause("your pieces close into a ring"),
        "Connected" if only(test, &["isType", "role"]) => (word(test.peek("role")) == "Mover")
            .then(|| Clause {
                words: "one unbroken chain of your pieces joins your sides of the board".into(),
                area: Some(Area { next: false, name: None }),
                partial: false,
            }),
        "Full" if only(test, &["isType"]) => clause("the board is full"),
        "In" if only(test, &["isType", "site", "region"]) => {
            let site = test.peek("site").call()?;
            if !is(site, "Last", "To", "lastType") {
                return None;
            }
            let region = test.peek("region").call().filter(|call| call.name() == "Sites")?;
            if !only(region, &["role", "name", "pid", "regionType"]) {
                return None;
            }
            let next = match word(region.peek("role")) {
                "Mover" => false,
                "Next" => true,
                _ => return None,
            };
            let name = match region.peek("name") {
                Arg::Text(name) => Some(name.clone()),
                _ => None,
            };
            Some(Clause {
                words: "you move a piece onto one of the ringed places".into(),
                area: Some(Area { next, name }),
                partial: false,
            })
        }
        _ => None,
    }
}

/// The number that a constant stands for.
fn unwrapped(arg: &Arg) -> &Arg {
    match arg {
        Arg::Call(call) if only(call, &["a"]) => call.peek("a"),
        arg => arg,
    }
}

/// `(count Pieces X)` or `(score X)` against a number.
fn comparison(test: &Call, terms: &Terms) -> Option<Clause> {
    let name = test.name();
    let (a, b) = (test.peek("valueA").call()?, unwrapped(test.peek("valueB")));
    let Arg::Int(number) = *b else { return None };
    if a.name() == "Score" && only(a, &["role"]) {
        let (who, _) = subject(word(a.peek("role")), terms)?;
        let possessive = if who == "you" { "your".into() } else { format!("{who}’s") };
        return match name {
            "Equals" | "Ge" => clause(format!("{possessive} score reaches {number}")),
            _ => None,
        };
    }
    let is_pieces = a.name() == "Count" && word(a.peek("of")) == "Pieces";
    let is_pieces = is_pieces || a.name() == "Count" && word(a.peek("countType")) == "Pieces";
    if !is_pieces || !only(a, &["countType", "of", "role"]) {
        return None;
    }
    let (who, has) = subject(word(a.peek("role")), terms)?;
    let pieces = |n: i32| if n == 1 { "piece" } else { "pieces" };
    match (name, number) {
        ("Equals", 0) => clause(format!("{who} {has} no pieces left")),
        ("Equals", n) => clause(format!("{who} {has} only {n} {} left", pieces(n))),
        ("Le", n) => clause(format!("{who} {has} {n} {} or fewer", pieces(n))),
        ("Lt", n) => clause(format!("{who} {has} fewer than {n} pieces")),
        _ => None,
    }
}

/// A piece is attacked and no move of its owner can change that.
fn checkmate(test: &Call, terms: &Terms) -> Option<Clause> {
    if test.name() != "And" || !only(test, &["a", "b"]) {
        return None;
    }
    let threatened = |call: &Call| -> Option<String> {
        if !is(call, "Is", "Threatened", "isType") || !only(call, &["isType", "what"]) {
            return None;
        }
        let id = call.peek("what").call().filter(|id| id.name() == "Id")?;
        match (id.peek("name"), word(id.peek("who"))) {
            (Arg::Text(name), "Next") => Some(name.clone()),
            _ => None,
        }
    };
    let inside_not = |call: &Call| -> Option<Call> {
        (call.name() == "Not").then(|| call.peek("a").call().cloned()).flatten()
    };
    let name = threatened(test.peek("a").call()?)?;
    let can = inside_not(test.peek("b").call()?)?;
    if can.name() != "Can" {
        return None;
    }
    let moves = can.peek("moves").call().filter(|moves| moves.name() == "Do")?;
    let prior = moves.peek("prior").call()?;
    if !is(prior, "ForEach", "Piece", "forEachType") || word(prior.peek("role")) != "Next" {
        return None;
    }
    let after = inside_not(moves.peek("ifAfterwards").call()?)?;
    if threatened(&after)? != name {
        return None;
    }
    let other = terms.other();
    let name = name.to_lowercase();
    clause(format!("{other}’s {name} is attacked and no move of theirs can save it"))
}

fn add(
    movements: &mut Vec<Movement>,
    piece: &str,
    owner: Option<usize>,
    moves: &Call,
    terms: &Terms,
) {
    let found = movements.iter().position(|m| m.piece == piece && m.owner == owner);
    let at = found.unwrap_or_else(|| {
        movements.push(Movement { piece: piece.to_owned(), owner, ..Movement::default() });
        movements.len() - 1
    });
    ways(moves, terms, "", &mut movements[at]);
}

/// Adds what a rule for moves lets a piece do, after the words in `when`.
fn ways(moves: &Call, terms: &Terms, when: &str, into: &mut Movement) {
    match moves.path() {
        "rules.play.moves.nonDecision.operators.logical.Or" => {
            let pair = [moves.peek("movesA"), moves.peek("movesB")];
            let pair = pair.into_iter().filter_map(Arg::call);
            for part in moves.peek("list").calls().chain(pair) {
                ways(part, terms, when, into);
            }
            into.more |= moves.peek("then").is_given();
        }
        "rules.play.moves.nonDecision.operators.logical.If" => {
            let start = moves.peek("cond").call().is_some_and(from_start);
            let inner = moves.peek("list").call().filter(|_| start && when.is_empty());
            match inner {
                Some(inner) if !moves.peek("elseList").is_given() => {
                    ways(inner, terms, "from the place it starts on, ", into);
                }
                _ => into.more = true,
            }
        }
        "rules.play.moves.nonDecision.effect.requirement.Do" => match moves.peek("prior").call() {
            Some(prior) => {
                ways(prior, terms, when, into);
                into.more = true;
            }
            None => into.more = true,
        },
        _ => match way(moves, terms) {
            Some(way) => {
                let words = sentence(format!("{when}{way}"));
                if !into.ways.contains(&words) {
                    into.ways.push(words);
                }
                into.more |= moves.peek("then").call().is_some_and(changes_board);
            }
            None => into.more = true,
        },
    }
}

/// `(is In (from) (sites Start (piece (what at:(from)))))`.
fn from_start(test: &Call) -> bool {
    is(test, "Is", "In", "isType")
        && test.peek("site").call().is_some_and(|site| site.name() == "From")
        && test
            .peek("region")
            .call()
            .is_some_and(|region| word(region.peek("regionType")) == "Start")
}

/// Whether what follows a move takes, adds or moves pieces, rather than only noting something.
fn changes_board(then: &Call) -> bool {
    let mut changes = false;
    then.visit(&mut |call| {
        changes |= matches!(
            call.name(),
            "Remove"
                | "Add"
                | "Custodial"
                | "Enclose"
                | "Intervene"
                | "Surround"
                | "Directional"
                | "FromTo"
                | "Sow"
                | "Push"
                | "Slide"
                | "Step"
                | "Hop"
                | "MoveAgain"
        );
    });
    changes
}

/// One simple way to move, without a capital or full stop.
fn way(moves: &Call, terms: &Terms) -> Option<String> {
    let move_type = match moves.path() {
        "rules.play.moves.decision.Move" => word(moves.peek("moveType")),
        _ => moves.name(),
    };
    let known = ["moveType", "from", "directions", "between", "to", "then", "walk"];
    if !only(moves, &known) {
        return None;
    }
    if let Some(from) = moves.peek("from").call()
        && (!only(from, &["loc"])
            || from.peek("loc").call().is_some_and(|loc| loc.name() != "From"))
    {
        return None;
    }
    let (place, places) = (terms.place, terms.places);
    match move_type {
        "Step" => {
            let way = direction(moves.peek("directions"), terms)?;
            let to = if way.is_empty() {
                format!("to a neighbouring {place}")
            } else {
                format!("one {place} {way}")
            };
            Some(match target(moves.peek("to"))? {
                Target::Empty => format!("it can step {to}, if that is empty"),
                Target::Takes => format!("it can take an enemy piece by moving {to} onto it"),
                Target::Both => format!(
                    "it can move {to}, onto an empty {place} or onto an enemy piece, which it takes"
                ),
            })
        }
        "Slide" => {
            let way = direction(moves.peek("directions"), terms)?;
            let way = if way.is_empty() { "in any straight line" } else { way };
            let to = moves.peek("to");
            let takes = match to.call().map(|to| to.peek("if").is_given()) {
                None | Some(false) if to.call().is_none_or(|to| only(to, &[])) => false,
                _ => match target(to)? {
                    Target::Empty => false,
                    Target::Takes | Target::Both => true,
                },
            };
            let distance = match moves.peek("between").call() {
                None => format!("any number of empty {places}"),
                Some(between) => {
                    let free = between.peek("if").call();
                    if !only(between, &["range", "if"])
                        || free.is_some_and(|free| !is(free, "Is", "Empty", "isType"))
                    {
                        return None;
                    }
                    match between.peek("range").call() {
                        None => format!("any number of empty {places}"),
                        Some(range) => {
                            let Arg::Int(n) = *unwrapped(range.peek("value")) else { return None };
                            if range.name() != "Exact" {
                                return None;
                            }
                            format!("exactly {} {places}", n)
                        }
                    }
                }
            };
            let end = if takes { ", and can take the first enemy piece in its way" } else { "" };
            Some(format!("it moves {distance} {way}{end}"))
        }
        "Hop" => {
            let way = direction(moves.peek("directions"), terms)?;
            let way = if way.is_empty() { "in any direction" } else { way };
            let between = moves.peek("between").call()?;
            if !only(between, &["if", "effect"]) {
                return None;
            }
            let test = between.peek("if").call()?;
            let over = if is(test, "Is", "Enemy", "isType") {
                "an enemy piece"
            } else if is(test, "Is", "Friend", "isType") {
                "one of your own pieces"
            } else {
                return None;
            };
            let takes = match between.peek("effect") {
                Arg::Missing => "",
                effect => {
                    let remove = applied(effect).filter(|call| call.name() == "Remove")?;
                    let at = remove.peek("locationFunction").call()?;
                    (at.name() == "Between").then_some(" and takes it")?
                }
            };
            matches!(target(moves.peek("to"))?, Target::Empty).then(|| {
                format!("it jumps {way} over {over} to the empty {place} behind it{takes}")
            })
        }
        "Leap" => {
            let (long, short) = leap(moves.peek("walk"))?;
            let jump = format!(
                "it jumps {long} {} straight and then {short} to the side, over anything in between",
                if long == 1 { place } else { places },
            );
            Some(match target(moves.peek("to"))? {
                Target::Empty => format!("{jump}, onto an empty {place}"),
                Target::Takes => format!("{jump}, to take an enemy piece"),
                Target::Both => format!("{jump}. It takes an enemy piece it lands on"),
            })
        }
        "Add" => {
            let to = moves.peek("to").call()?;
            let region = to.peek("region").call()?;
            (only(to, &["region"]) && word(region.peek("regionType")) == "Empty")
                .then(|| format!("you put it on any empty {place}"))
        }
        _ => None,
    }
}

enum Target {
    /// Only an empty site.
    Empty,
    /// Only an enemy, which is taken.
    Takes,
    /// Either of the two.
    Both,
}

fn target(to: &Arg) -> Option<Target> {
    let to = to.call()?;
    if !only(to, &["if", "effect"]) {
        return None;
    }
    let test = to.peek("if").call()?;
    let effect = to.peek("effect");
    let takes_at_to = |call: &Call| {
        call.name() == "Remove"
            && call.peek("locationFunction").call().is_some_and(|at| at.name() == "To")
    };
    if is(test, "Is", "Empty", "isType") {
        return (!effect.is_given()).then_some(Target::Empty);
    }
    if is(test, "Is", "Enemy", "isType") {
        return applied(effect).filter(|call| takes_at_to(call)).map(|_| Target::Takes);
    }
    // Not onto a friend, and an enemy there is taken.
    let friend = test.name() == "Not"
        && test.peek("a").call().is_some_and(|a| is(a, "Is", "Friend", "isType"));
    let applied = applied(effect)?;
    let takes = takes_at_to(applied)
        || applied.name() == "If"
            && applied.peek("cond").call().is_some_and(|c| is(c, "Is", "Enemy", "isType"))
            && applied.peek("list").call().is_some_and(takes_at_to);
    (friend && takes).then_some(Target::Both)
}

/// Words for where a piece goes, or nothing if the rule does not say.
fn direction(directions: &Arg, terms: &Terms) -> Option<&'static str> {
    let straight = if terms.square { "up, down or sideways" } else { "to a neighbouring side" };
    let one = match directions {
        Arg::Missing => return Some(""),
        Arg::Word(word) => word.name,
        Arg::Call(call) if only(call, &["relativeDirections", "absoluteDirection"]) => {
            let mut words: Vec<&str> = call.peek("relativeDirections").items_of_words().collect();
            words.sort_unstable();
            return match words[..] {
                ["FL", "FR"] => Some("diagonally forward"),
                ["BL", "BR"] => Some("diagonally backward"),
                ["Forward"] => Some("straight forward"),
                _ => None,
            };
        }
        _ => return None,
    };
    match one {
        "Forward" => Some("straight forward"),
        "Backward" => Some("straight back"),
        "Orthogonal" => Some(straight),
        "Diagonal" => Some("diagonally"),
        "Adjacent" | "All" => Some(""),
        _ => None,
    }
}

/// The long and short sides of a jump such as a knight's.
fn leap(walk: &Arg) -> Option<(usize, usize)> {
    let Arg::List(walks) = walk else { return None };
    let mut shape = None;
    for steps in walks {
        let Arg::List(steps) = steps else { return None };
        let steps: Vec<&str> = steps.iter().map(word).collect();
        let turn = steps.iter().position(|&s| s == "R" || s == "L")?;
        let (first, rest) = steps.split_at(turn);
        let rest = &rest[1..];
        if !first.iter().chain(rest).all(|&s| s == "F") || first.is_empty() || rest.is_empty() {
            return None;
        }
        let sides = (first.len().max(rest.len()), first.len().min(rest.len()));
        if shape.is_some_and(|shape| shape != sides) {
            return None;
        }
        shape = Some(sides);
    }
    shape
}

/// Whether every move of a rule takes a piece.
fn only_takes(moves: &Call) -> bool {
    match moves.path() {
        "rules.play.moves.nonDecision.operators.logical.Or" => {
            let pair = [moves.peek("movesA"), moves.peek("movesB")];
            let pair = pair.into_iter().filter_map(Arg::call);
            let mut parts = moves.peek("list").calls().chain(pair).peekable();
            parts.peek().is_some() && parts.all(only_takes)
        }
        "rules.play.moves.nonDecision.operators.foreach.ForEach" => {
            moves.peek("specificMoves").call().is_some_and(only_takes)
        }
        _ => {
            let takes = |place: &str| {
                let part = moves.peek(place).call();
                part.and_then(|part| applied(part.peek("effect")))
                    .is_some_and(|call| call.name() == "Remove")
            };
            takes("between") || takes("to")
        }
    }
}

trait Words {
    fn items_of_words(&self) -> impl Iterator<Item = &'static str>;
}

impl Words for Arg {
    fn items_of_words(&self) -> impl Iterator<Item = &'static str> {
        let items = match self {
            Arg::List(items) => items.as_slice(),
            arg => std::slice::from_ref(arg),
        };
        items.iter().filter_map(|item| match item {
            Arg::Word(word) => Some(word.name),
            _ => None,
        })
    }
}
