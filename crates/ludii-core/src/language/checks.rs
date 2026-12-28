//! Why a constructor turns down arguments that have the right types. Java then tries the next one.
//!
//! The table lists the simple conditions on which arguments are given. The rest are written out here
//! for each Java class that throws, whether it means to or trips over a missing value.
//!
//! Some failures are left to whoever builds the game, because no other constructor could take the
//! arguments instead: board sizes that cannot be worked out, such as `(square (/ 4 0))`, a negative
//! number of rings, and more dice than fit in memory. One is not followed at all: Java breaks down on
//! `(who ...)` and `(sites Empty ...)` when their level or container needs a position but claims not
//! to, as in `(who at:1 level:(mapEntry P1))`.

use super::literal::Meaning;
use super::matcher::{Choice, Matcher, Placement, Wanted};
use super::names::{in_brackets, keyword};
use super::tokens::Kind;
use super::{Call, Check, Class, Parameter, Problem};

const MAX_PLAYERS: i32 = 16;
const BOARD: &str = "game.equipment.container.board.Board";
const ITEM: Wanted = Wanted { class: "game.equipment.Item", depth: 0 };

/// The arguments about to be passed to a constructor.
pub(super) struct Given<'m> {
    matcher: &'m Matcher<'m>,
    placement: &'m Placement,
}

impl<'m> Given<'m> {
    pub(super) fn new(matcher: &'m Matcher, placement: &'m Placement) -> Self {
        Self { matcher, placement }
    }

    /// The node given for the parameter called `name`.
    fn node(&self, name: &str) -> Option<u32> {
        let parameters = &self.placement.constructor.parameters;
        let mut named = parameters.iter().zip(&self.placement.slots);
        named.find_map(|(p, slot)| slot.filter(|_| p.name == name))
    }

    fn has(&self, name: &str) -> bool {
        self.node(name).is_some()
    }

    /// Whether the constructor has a parameter called `name` at all.
    fn takes(&self, name: &str) -> bool {
        self.placement.constructor.parameters.iter().any(|p| p.name == name)
    }

    /// How many of these parameters are given. Two can share a name.
    fn count(&self, names: &[&str]) -> usize {
        let named = self.placement.constructor.parameters.iter().zip(&self.placement.slots);
        named.filter(|(p, slot)| slot.is_some() && names.contains(&p.name)).count()
    }

    /// The whole number that a node stands for.
    fn number(&self, node: u32) -> Option<i32> {
        match self.matcher.meanings[node as usize] {
            Meaning::Int(value, _) => Some(value),
            _ => None,
        }
    }

    fn int(&self, name: &str) -> Option<i32> {
        self.number(self.node(name)?)
    }

    /// The fixed word given for `name`.
    fn word(&self, name: &str) -> Option<&'static str> {
        match self.matcher.meanings[self.node(name)? as usize] {
            Meaning::Words(words) => words.first().map(|word| word.name),
            _ => None,
        }
    }

    /// The fixed word that comes first, which often says what the rest is about.
    fn first_word(&self) -> Option<&'static str> {
        self.word(self.placement.constructor.parameters.first()?.name)
    }

    fn text(&self, name: &str) -> Option<&str> {
        match &self.matcher.tree.node(self.node(name)?).kind {
            Kind::Quoted(text) => Some(text),
            _ => None,
        }
    }

    /// The items of the list given for `name`.
    fn items(&self, name: &str) -> Option<&[u32]> {
        self.node(name).map(|node| self.matcher.tree.children(node))
    }

    fn length(&self, name: &str) -> Option<usize> {
        self.items(name).map(<[u32]>::len)
    }

    /// Whether every item of the list given for `name` is itself a list of two or more.
    fn has_pairs(&self, name: &str) -> bool {
        let is_pair = |&item: &u32| self.matcher.tree.children(item).len() >= 2;
        self.items(name).is_none_or(|items| items.iter().all(is_pair))
    }
}

/// Says why `class` cannot be built from these arguments.
pub(super) fn check(class: &'static Class, given: &Given) -> Result<(), String> {
    let checks = &given.placement.constructor.checks;
    for check in checks {
        let (fits, wanted): (fn(usize) -> bool, _) = match check {
            Check::ExactlyOne(_) => (|n| n == 1, "needs exactly one of"),
            Check::AtMostOne(_) => (|n| n <= 1, "takes only one of"),
            Check::AtLeastOne(_) => (|n| n >= 1, "needs at least one of"),
            Check::Never | Check::Other(_) => continue,
        };
        let names = names_of(check);
        if !fits(given.count(names)) {
            let mut labels: Vec<_> = names.iter().copied().map(keyword).collect();
            labels.dedup();
            return Err(format!("{wanted} {}", labels.join(", ")));
        }
    }
    particular(class.name, given)
}

/// Turns down a game that gives two arguments of one group of alternatives.
///
/// Java parses a game before it compiles it, and its parser is stricter here than the constructors.
/// It does not look at metadata.
pub(super) fn one_of_each_group(game: &Call) -> Result<(), Problem> {
    let mut result = Ok(());
    game.visit(&mut |call| {
        let mut before: Option<&Parameter> = None;
        for (parameter, _) in call.given() {
            if let Some(other) = before.filter(|p| p.group.is_some() && p.group == parameter.group)
                && result.is_ok()
            {
                let (one, two) = (keyword(other.name), keyword(parameter.name));
                let name = in_brackets(call.class.name);
                let message = format!("{name} takes only one of {one}, {two}");
                result = Err(Problem::invalid(message, call.span));
            }
            before = Some(parameter);
        }
    });
    result
}

fn names_of(check: &Check) -> &[&'static str] {
    match check {
        Check::ExactlyOne(names) | Check::AtMostOne(names) | Check::AtLeastOne(names) => names,
        Check::Never | Check::Other(_) => &[],
    }
}

fn require(holds: bool, problem: &str) -> Result<(), String> {
    if holds { Ok(()) } else { Err(problem.to_owned()) }
}

fn particular(class: &str, given: &Given) -> Result<(), String> {
    let Some(short) = class.strip_prefix("game.").or_else(|| class.strip_prefix("metadata."))
    else {
        return Ok(());
    };
    match short {
        "players.Players" => player_count(given),
        "match.Games" => require(given.length("games") != Some(0), "needs at least one game"),

        "equipment.Equipment" => has_board(given),
        "equipment.component.tile.Tile" => range(given, "numSides", 0, 16),
        "equipment.container.board.custom.MancalaBoard" => range(given, "rows", 2, 6),
        "equipment.container.other.Dice" => dice(given),
        "equipment.container.other.Deck" => deck(given),
        "equipment.other.Dominoes" => range(given, "upTo", 0, 16),
        "equipment.other.Map" => {
            require(given.length("keys") == given.length("values"), "needs as many values as keys")
        }

        "rules.start.deductionPuzzle.Set" => {
            require(given.has_pairs("pairs"), "needs a site and a value in each pair")
        }
        "rules.start.place.Place" => require(
            given.length("counts") != Some(0) || given.has("items"),
            "needs at least one number in 'counts:'",
        ),
        "rules.start.set.Set" => {
            require(given.first_word() != Some("Score") || given.has("role"), "needs a player")
        }
        "rules.play.moves.nonDecision.effect.set.Set" => next_player(given),
        "rules.play.moves.decision.Move" => decision_move(given),

        "functions.booleans.is.Is" => tree_owner(given),
        "functions.region.sites.Sites" => sites(given),
        "functions.ints.trackSite.TrackSite" => require(
            !given.takes("steps") || given.count(&["player", "name", "role"]) <= 1,
            "takes only one of player, name, role",
        ),

        "functions.graph.generators.basis.hex.Hex" | "functions.graph.generators.basis.tri.Tri" => {
            shape(given, &["NoShape"])
        }
        "functions.graph.generators.basis.square.Square" => shape(given, &["NoShape", "Rectangle"]),
        "functions.graph.generators.basis.celtic.Celtic" => outline(given),
        "functions.graph.generators.basis.tiling.Tiling" => match given.first_word() {
            Some("T3636" | "T33344" | "T3464" | "T488") => outline(given),
            // Java has a fixed size for the others.
            _ => Ok(()),
        },
        "functions.graph.generators.shape.Repeat" => {
            require(given.count(&["poly", "polys"]) > 0, "needs a polygon or a list of polygons")
        }
        "functions.graph.generators.shape.concentric.Concentric" => concentric(given),
        "util.graph.Graph" => graph(given),

        "graphics.util.colour.Colour" => colour(given),
        "graphics.region.Region" | "graphics.show.Show" if given.count(&["sites", "site"]) > 1 => {
            Err("takes only one of sites, site".to_owned())
        }
        // The language has these words, but Java does nothing with them.
        "graphics.no.No" => unused_words(given, &["HandScale", "MaskedColour"]),
        "graphics.show.Show" => unused_words(given, &["Hints"]),
        "graphics.board.Board" | "graphics.piece.Piece" => unused_words(given, &["Hidden"]),
        // Java unboxes a missing value here.
        "recon.concept.Concept" => require(
            !given.takes("valueDouble") || given.count(&["valueDouble", "valueBoolean"]) > 0,
            "needs a value",
        ),
        _ => Ok(()),
    }
}

fn range(given: &Given, name: &str, low: i32, high: i32) -> Result<(), String> {
    let fits = given.int(name).is_none_or(|value| (low..=high).contains(&value));
    require(fits, &format!("needs {name} between {low} and {high}"))
}

fn player_count(given: &Given) -> Result<(), String> {
    let listed = given.length("players").is_some_and(|n| n > MAX_PLAYERS as usize + 1);
    require(!listed, "cannot have more than 16 players")?;
    let count = given.int("numPlayers");
    require(count.is_none_or(|n| (0..=MAX_PLAYERS).contains(&n)), "needs between 0 and 16 players")
}

fn has_board(given: &Given) -> Result<(), String> {
    let is_board = |&item: &u32| {
        matches!(given.matcher.choice(item, ITEM),
            Some(Choice::Call { class, .. }) if class.fits(BOARD))
    };
    require(given.items("items").is_none_or(|items| items.iter().any(is_board)), "needs a board")
}

fn dice(given: &Given) -> Result<(), String> {
    let by_die = given.length("facesByDie");
    let negative = given.int("num").is_some_and(|num| num < 0);
    require(!negative || by_die.is_some(), "cannot have a negative number of dice")?;
    range(given, "d", 0, 100)?;
    if given.has("d") {
        return Ok(());
    }
    let faces = given.length("faces");
    require(faces.or(by_die).is_none_or(|n| n <= 100), "cannot have more than 100 faces")?;
    // Java reads the first die's faces.
    require(faces.is_some() || by_die != Some(0), "needs the faces of at least one die")
}

/// Java fills the card values and types for ranks 1 to the number of cards in a suit.
fn deck(given: &Given) -> Result<(), String> {
    match given.length("cards") {
        Some(cards) => require(cards > 0, "needs at least one card"),
        None => range(given, "cardsBySuit", 1, 13),
    }
}

/// Java asks a missing player for its index.
fn next_player(given: &Given) -> Result<(), String> {
    let applies = given.word("setType") == Some("NextPlayer");
    require(
        !applies || given.count(&["who", "nextPlayers"]) > 0,
        "needs a player or a list of players",
    )
}

fn decision_move(given: &Given) -> Result<(), String> {
    match given.first_word() {
        Some("Bet") => {
            require(given.count(&["who", "role"]) == 1, "needs exactly one of who, role")
        }
        Some("Promote") => {
            require(given.count(&["who", "role"]) <= 1, "takes only one of who, role")
        }
        Some("Propose" | "Vote") => require(
            given.count(&["message", "messages"]) <= 1,
            "takes only one of message, messages",
        ),
        Some("Remove") => require(
            given.count(&["locationFunction", "regionFunction"]) == 1,
            "needs exactly one site or set of sites",
        ),
        Some("Set") => next_player(given),
        _ => Ok(()),
    }
}

/// Java asks a missing player for its index.
fn tree_owner(given: &Given) -> Result<(), String> {
    let of_player = matches!(
        given.first_word(),
        Some("Tree" | "SpanningTree" | "CaterpillarTree" | "TreeCentre")
    );
    require(!of_player || given.count(&["who", "role"]) > 0, "needs a player")
}

fn sites(given: &Given) -> Result<(), String> {
    if given.takes("siteType") && given.takes("name") && given.takes("role") {
        let name = given.text("name");
        require(name != Some(""), "needs a name that is not empty")?;
        let players = given.count(&["player", "role"]);
        return if name.is_some_and(is_coordinate) {
            require(players == 0, "takes no player with a coordinate")
        } else {
            require(players <= 1, "takes only one of player, role")
        };
    }
    // Java asks a missing player for its index.
    let crossing = given.word("regionType") == Some("Crossing");
    require(!crossing || given.count(&["who", "role"]) > 0, "needs a player")
}

/// Java's `StringRoutines.isCoordinate`, such as for "A1", "AA12" or "37".
fn is_coordinate(name: &str) -> bool {
    let letters = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let bytes = letters.as_bytes();
    letters.len() < name.len()
        && bytes.len() <= 3
        && (bytes.len() < 3 || bytes[0] == bytes[1])
        && bytes.iter().all(u8::is_ascii_alphabetic)
}

/// A board on a grid of squares, hexagons or triangles: a known shape and a size, or an outline.
fn shape(given: &Given, unknown: &[&str]) -> Result<(), String> {
    let known = given.word("shape").is_none_or(|shape| !unknown.contains(&shape));
    require(known, "cannot make a board of that shape")?;
    outline(given)
}

/// Java reads the sides when there is no polygon.
fn outline(given: &Given) -> Result<(), String> {
    let fits = !given.takes("poly") || given.count(&["poly", "sides"]) > 0;
    require(fits, "needs a size, a polygon or a list of sides")
}

fn concentric(given: &Given) -> Result<(), String> {
    let by_rings = given.has("rings") && (given.has("shape") || given.has("sides"));
    require(by_rings || given.has("cells"), "needs rings with a shape or sides, or a list of cells")
}

/// Java reads two numbers from every vertex and edge. It skips an edge to a vertex past the last one,
/// but breaks down on one to a vertex below 0.
fn graph(given: &Given) -> Result<(), String> {
    let pairs = given.has_pairs("vertices") && given.has_pairs("edges");
    require(pairs, "needs two numbers for each vertex and edge")?;
    let vertices = given.length("vertices").unwrap_or(0);
    let is_known = |edge: u32| {
        let ends = given.matcher.tree.children(edge).iter().take(2);
        let ends: Vec<i32> = ends.filter_map(|&end| given.number(end)).collect();
        ends.iter().all(|&end| end >= 0) || ends.iter().any(|&end| end >= vertices as i32)
    };
    let edges = given.items("edges").unwrap_or_default();
    require(edges.iter().all(|&edge| is_known(edge)), "counts its vertices from 0")
}

fn unused_words(given: &Given, words: &[&str]) -> Result<(), String> {
    let unused = given.first_word().filter(|word| words.contains(word));
    unused.map_or(Ok(()), |word| Err(format!("does nothing with the word {word}")))
}

fn colour(given: &Given) -> Result<(), String> {
    for name in ["r", "g", "b", "a"] {
        range(given, name, 0, 255)?;
    }
    require(given.text("hexCode").is_none_or(is_colour_code), "needs a colour such as \"#00ff1a\"")
}

/// What Java's `Color.decode` reads: a decimal, hexadecimal or octal number.
fn is_colour_code(code: &str) -> bool {
    let unsigned = code.strip_prefix(['+', '-']).unwrap_or(code);
    let prefixed = |prefix| unsigned.strip_prefix(prefix);
    let (digits, radix) =
        if let Some(rest) = prefixed("#").or_else(|| prefixed("0x")).or_else(|| prefixed("0X")) {
            (rest, 16)
        } else if unsigned.len() > 1 && unsigned.starts_with('0') {
            (&unsigned[1..], 8)
        } else {
            (unsigned, 10)
        };
    !digits.starts_with(['+', '-']) && i32::from_str_radix(digits, radix).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_coordinates_and_colours() {
        for name in ["A1", "ZZ123", "37", "AAB1"] {
            assert!(is_coordinate(name), "{name}");
        }
        for name in ["", "A", "1A", "ABC1", "Home1"] {
            assert!(!is_coordinate(name), "{name}");
        }
        assert!(is_colour_code("#00ff1a") && is_colour_code("255") && is_colour_code("0x10"));
        assert!(!is_colour_code("red") && !is_colour_code("#") && !is_colour_code("#-1"));
    }
}
