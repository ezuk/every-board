//! Small texts, matched and broken.

use super::*;
use crate::budget::{Budget, CancelFlag};
use crate::error::{ErrorKind, Stage};

fn game(rules: &str) -> String {
    format!(
        "(game \"T\" (players 2) (equipment {{(board (square 3)) (piece \"Disc\" Each)}}) \
         (rules (play {rules}) (end (if (no Moves Next) (result Mover Win)))))"
    )
}

fn matched(text: &str) -> Call {
    match_game(text, &Budget::unlimited()).unwrap_or_else(|problem| panic!("{problem}: {text}"))
}

/// The first call of the named class, by its simple name.
fn find<'a>(call: &'a Call, name: &str) -> &'a Call {
    let mut found = None;
    call.visit(&mut |inner| {
        if found.is_none() && inner.class.name.ends_with(name) {
            found = Some(inner);
        }
    });
    found.unwrap_or_else(|| panic!("no {name}"))
}

/// Which parameters of a call were given, with the capitals of the labels an author writes.
fn given(call: &Call) -> Vec<String> {
    call.given().map(|(parameter, _)| names::keyword(parameter.name)).collect()
}

fn word(class: &'static str, name: &'static str) -> Arg {
    Arg::Word(Word { class, name })
}

#[test]
fn places_arguments_around_the_ones_left_out() {
    let root = matched(&game("(move Add (to (sites Empty)) (then (moveAgain)))"));
    assert_eq!(root.class.name, "game.Game");
    assert_eq!(given(&root), ["name", "players", "equipment", "rules"]);
    let add = find(&root, "decision.Move");
    assert_eq!(given(add), ["moveType", "to", "then"]);
    let piece = find(&root, "component.Piece");
    assert_eq!(piece.arg("role"), &word("game.types.play.RoleType", "Each"));
}

#[test]
fn reads_labels_lists_numbers_and_words() {
    let root = matched(&game("(move Step (directions {N sW}) (to if:(= 1 Off)))"));
    let step = find(&root, "decision.Move");
    assert_eq!(given(step), ["moveType", "directions", "to"]);
    let to = find(&root, "moves.To");
    assert_eq!(given(to), ["if"]);
    let equals = find(&root, "math.Equals");
    assert_eq!(equals.args[..2], [Arg::Int(1), Arg::Int(-1)]);
}

#[test]
fn keeps_the_place_of_each_call() {
    let text = game("(forEach Piece)");
    let call = find(&matched(&text), "ForEach").span;
    assert_eq!(&text[call.start as usize..call.end as usize], "(forEach Piece)");
}

#[test]
fn loses_a_label_followed_by_a_space_as_java_does() {
    let tight = matched(&game("(move Add (to (sites Empty)) count:2)"));
    assert_eq!(given(find(&tight, "decision.Move")), ["moveType", "to", "count"]);
    // With the space the label is gone, and nothing takes a bare number there.
    assert!(
        match_game(&game("(move Add (to (sites Empty)) count: 2)"), &Budget::unlimited()).is_err()
    );
}

#[test]
fn takes_an_application_constant_as_a_number_only() {
    let off = matched(&game("(move Add (to (sites {Off Infinity 1})))"));
    let sites = find(&off, "sites.Sites");
    let Arg::List(items) = &sites.args[0] else { panic!("{sites:?}") };
    let values: Vec<_> = items.iter().map(|item| format!("{item:?}")).collect();
    assert_eq!(values, ["Int(-1)", "Int(1000000000)", "Int(1)"]);
}

#[test]
fn takes_the_form_of_sites_that_java_takes() {
    let cases = [
        ("(sites Cell)", vec!["regionType"]),
        ("(sites)", vec![]),
        // Java takes one of three forms, which one depends on the run. All give no sites.
        ("(sites {})", vec!["coords"]),
        ("(sites {0 1})", vec!["sites"]),
        ("(sites P1)", vec!["role"]),
    ];
    for (sites, expected) in cases {
        let root = matched(&game(&format!("(move Add (to {sites}))")));
        assert_eq!(given(find(&root, "sites.Sites")), expected, "{sites}");
    }
}

#[test]
fn repeats_list_items_only_in_the_java_record() {
    let text = game("(move Add (to (union {(sites Cell) (sites Top)})))");
    let items = |call: &Call| match &find(call, "math.Union").args[0] {
        Arg::List(items) => items.len(),
        other => panic!("{other:?}"),
    };
    assert_eq!(items(&matched(&text)), 2);
    let record = java_record_of_game(&text, &Budget::unlimited()).expect("matches");
    assert_eq!(items(&record), 3);
}

#[test]
fn takes_the_first_form_in_the_source_when_several_fit() {
    let root = matched(
        &game("(move Add (to (sites Empty)))")
            .replace("(square 3)", "(square (poly {{0 0} {0 3} {3 3}}))"),
    );
    let poly = find(&root, "graph.Poly");
    assert!(poly.constructor.parameters[0].class.ends_with("Float"));
}

#[test]
fn reads_past_the_computer_players() {
    let text = "(metadata (info {(description \"d\")}) (ai (nothing \"like)\" this ?!)))";
    let root = match_metadata(text, &Budget::unlimited()).expect("matches").expect("present");
    assert_eq!(root.arg("ai"), &Arg::Skipped);
    assert_eq!(match_metadata("", &Budget::unlimited()), Ok(None));
    assert_eq!(match_metadata("  ", &Budget::unlimited()), Ok(None));
}

#[test]
fn matches_a_match() {
    let text = "(match \"M\" (players 2) (games {(subgame \"A\") (subgame \"B\" next:0)}) \
                (end {(if (>= (matchScore P1) 2) (result P1 Win))}))";
    assert_eq!(matched(text).class.name, "game.match.Match");
}

/// Each broken text, the part of it that is blamed and a piece of the message.
#[test]
fn says_what_is_wrong_and_where() {
    let cases: &[(&str, &str, &str)] = &[
        ("(move Add (too (sites Empty)))", "(too (sites Empty))", "Did you mean '(to ...)'?"),
        ("(move Add (to (sites Emty)))", "Emty", "Did you mean 'Empty'?"),
        (
            "(move Add (to (sites Empty) iff:True))",
            "True",
            "has no argument called 'iff'. Did you mean 'if:'?",
        ),
        ("(move Add)", "(move Add)", "is missing 'to'"),
        ("(move Add (to (sites Empty)) 5)", "5", "(move ...)"),
        ("(move Add (to 5 6 7 8 9 10 11 12))", "", "(to ...)"),
        ("(Move Add (to (sites Empty)))", "(Move Add (to (sites Empty)))", "small letter"),
        ("(move Add (to equipment))", "equipment", "needs brackets"),
        ("(move Add (to (sites {1 \"A1\"})))", "{1 \"A1\"}", "not all of one kind"),
        ("(move Add (to \"x\"))", "\"x\"", "but found \"x\""),
        ("(forEach Piece 4.5)", "4.5", "(forEach ...)"),
        ("(move Add (to (sites Empty) if:(+ 1 2)))", "(+ 1 2)", "Expected a condition"),
        ("(move Add (to (sites Empty)) (to (sites Empty)))", "(to (sites Empty))", "(move ...)"),
        ("(move Add to:(to (sites Empty)))", "(to (sites Empty))", "has no argument called 'to'"),
        ("(move Add (to {1 2}))", "{1 2}", "list"),
        ("(move Add (to (sites Empty))", "(", "never closed"),
        ("(move Add (to (sites {\"A1)))", "", "quote is never closed"),
        ("(move Add, (to (sites Empty)))", ",", "Unexpected ','"),
        ("(move Add (to (sites Empty)) , )", ",", "Unexpected ','"),
        ("(move Add ((sites Empty)))", "((sites Empty))", "name after '('"),
    ];
    for &(rules, blamed, message) in cases {
        let text = game(rules);
        let problem = match_game(&text, &Budget::unlimited()).expect_err(rules);
        let span = problem.span();
        let found = &text[span.start as usize..span.end as usize];
        assert!(problem.message().contains(message), "{rules}: {problem} at {found}");
        if blamed == "(" {
            assert_eq!(found, "(", "{rules}: {problem}");
        } else if !blamed.is_empty() {
            assert_eq!(found, blamed, "{rules}: {problem}");
        }
    }
}

/// Swaps the board of a small game for another shape and says whether it still matches.
fn with_shape(shape: &str) -> Result<Call, Problem> {
    let text = game("(forEach Piece)").replace("(square 3)", shape);
    match_game(&text, &Budget::unlimited())
}

#[test]
fn turns_down_what_a_constructor_refuses() {
    let cases = [
        ("(players 2)", "(players 40)", "between 0 and 16"),
        ("(board (square 3)) ", "", "needs a board"),
        ("(piece \"Disc\" Each)", "(dice d:200 num:2)", "between 0 and 100"),
        ("(piece \"Disc\" Each)", "(dice num:-1)", "negative number of dice"),
        ("(no Moves Next)", "(is Mover Next P1)", "(is ...)"),
        ("(no Moves Next)", "(is Tree)", "needs a player"),
        ("(forEach Piece)", "(move Set NextPlayer)", "needs a player"),
        ("(rules (", "(rules (start (set Score 5)) (", "needs a player"),
        ("(rules (", "(rules (start (place \"Disc\" {\"A1\"} counts:{})) (", "in 'counts:'"),
    ];
    for (from, to, message) in cases {
        let text = game("(forEach Piece)").replacen(from, to, 1);
        let problem = match_game(&text, &Budget::unlimited()).expect_err(to);
        assert!(problem.message().contains(message), "{to}: {problem}");
    }
}

#[test]
fn takes_the_board_shapes_that_java_builds() {
    let built = [
        "(square Diamond 3)",
        "(hex Star 2)",
        "(tri {2 3})",
        "(tiling T31212)",
        "(tiling T333333_33434)",
        "(tiling T488 3)",
        "(graph vertices:{{0 0} {0 1}} edges:{{0 1}})",
        "(graph vertices:{{0 0} {0 1}} edges:{{-1 2}})",
    ];
    for shape in built {
        assert!(with_shape(shape).is_ok(), "{shape}");
    }
    let refused = [
        ("(square NoShape 3)", "shape"),
        ("(square Rectangle 3)", "shape"),
        ("(hex)", "needs a size"),
        ("(tiling T488)", "needs a size"),
        ("(repeat 2 2 step:{{1 0} {0 1}})", "needs a polygon"),
        ("(concentric Square)", "needs rings"),
        ("(celtic)", "celtic"),
        ("(graph vertices:{{0 0} {0 1}} edges:{{0 -1}})", "from 0"),
        ("(graph vertices:{{0 0} {0}})", "two numbers"),
    ];
    for (shape, message) in refused {
        let problem = with_shape(shape).expect_err(shape);
        assert!(problem.message().contains(message), "{shape}: {problem}");
    }
}

/// The constructor of `to` takes both, but Java's parser does not.
#[test]
fn turns_down_two_alternatives() {
    let problem = match_game(&game("(move Add (to (sites Empty) 0))"), &Budget::unlimited());
    let problem = problem.expect_err("two places");
    assert_eq!(problem.message(), "(to ...) takes only one of region, loc");
    // Metadata does not go through that parser.
    let metadata = "(metadata (recon {(concept \"x\" 3 true)}))";
    assert!(match_metadata(metadata, &Budget::unlimited()).is_ok());
}

#[test]
fn turns_down_metadata_words_that_do_nothing() {
    for (metadata, word) in [("(no HandScale)", "HandScale"), ("(show Hints)", "Hints")] {
        let text = format!("(metadata (graphics {{{metadata}}}))");
        let problem = match_metadata(&text, &Budget::unlimited()).expect_err(metadata);
        assert!(problem.message().contains(word), "{metadata}: {problem}");
    }
}

#[test]
fn keeps_messages_short() {
    let long = "a".repeat(100_000);
    for rules in [format!("(move {long})"), format!("(move \"{long}\")"), format!("({long})")] {
        let problem = match_game(&game(&rules), &Budget::unlimited()).expect_err("nonsense");
        assert!(problem.message().len() < 300, "{}", problem.message().len());
    }
}

#[test]
fn reports_the_kind_of_problem() {
    let syntax = match_game("(game", &Budget::unlimited()).expect_err("open");
    assert_eq!(syntax.clone().into_error(None).stage(), Stage::Parsing);
    for text in ["", "hello", "()", "((("] {
        assert!(match_game(text, &Budget::unlimited()).is_err(), "{text:?}");
    }
    let few = Budget::new(20, CancelFlag::new());
    let problem = match_game(&game("(forEach Piece)"), &few).expect_err("little work");
    assert_eq!(problem.kind(), &ErrorKind::TooMuchWork);
    let cancel = CancelFlag::new();
    cancel.cancel();
    let stopped = match_game(&game("(forEach Piece)"), &Budget::new(1 << 30, cancel));
    assert_eq!(stopped.expect_err("cancelled").kind(), &ErrorKind::Cancelled);
}

/// Every amount of work gives the whole answer or says that it ran out.
#[test]
fn never_blames_the_text_when_the_work_runs_out() {
    let text = game("(move Add (to (sites Empty)) (then (moveAgain)))");
    let whole = matched(&text);
    let enough =
        (0..100_000).find(|&work| match match_game(&text, &Budget::new(work, CancelFlag::new())) {
            Ok(call) => {
                assert_eq!(call, whole);
                true
            }
            Err(problem) => {
                assert_eq!(problem.kind(), &ErrorKind::TooMuchWork, "{work}: {problem}");
                false
            }
        });
    assert!(enough.is_some());
}

#[test]
fn limits_nesting_on_a_small_stack() {
    let deep = |n: usize| game(&format!("{}1{}", "(+ 1 ".repeat(n), ")".repeat(n)));
    let problem = match_game(&deep(10_000), &Budget::unlimited()).expect_err("deep");
    assert_eq!(problem.kind(), &ErrorKind::TooLarge);
    // Just inside the limit, matching and explaining fit in the 1 MB that WASM has.
    let calls = |inner: &str| {
        game(&format!("(if {}{inner}{} (pass))", "(not ".repeat(185), ")".repeat(185)))
    };
    let texts = [deep(190), calls("true"), calls("5")];
    let results = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || texts.map(|text| match_game(&text, &Budget::unlimited()).is_ok()));
    let results = results.expect("thread").join().expect("no overflow");
    assert_eq!(results, [false, true, false]);
}

#[test]
fn limits_the_number_of_parts() {
    let many = "1 ".repeat((1 << 20) + 1);
    let problem =
        match_game(&game(&format!("(move Add (to (sites {{{many}}})))")), &Budget::unlimited());
    assert_eq!(problem.expect_err("huge").kind(), &ErrorKind::TooLarge);
}

/// The label is lost, but the value after the space must not be read from the start again.
#[test]
fn reads_a_long_label_followed_by_a_space_quickly() {
    let text = game(&format!("(move Add (to (sites Empty)) {}: 2)", "a".repeat(200_000)));
    let problem = match_game(&text, &Budget::new(5_000_000, CancelFlag::new()));
    assert_eq!(problem.expect_err("no place for 2").kind(), &ErrorKind::Invalid);
}

#[test]
fn stays_quick_when_every_placement_fails() {
    let many = "(sites Empty) ".repeat(2_000);
    let nested = (0..20).fold(format!("{{{many}}} Nonsense:1"), |inner, _| {
        format!("(union {{(union {{{inner}}})}})")
    });
    let budget = Budget::new(5_000_000, CancelFlag::new());
    let problem = match_game(&game(&format!("(move Add (to {nested}))")), &budget);
    assert_ne!(problem.expect_err("broken").kind(), &ErrorKind::TooMuchWork);
}

#[test]
fn remembers_what_was_read() {
    let root = matched(&game("(move Step (from (mover)) (to if:(= 1 Off)))"));
    let step = find(&root, "decision.Move");
    let unread = |call: &Call| -> Vec<_> { call.unread().iter().map(|(_, name)| *name).collect() };
    assert_eq!(unread(step), ["moveType", "from", "to"]);
    assert_eq!((step.word(), unread(step)), ("Step", vec!["from", "to"]));

    // Looking is not reading, and reading a part leaves the parts inside it.
    assert_ne!(step.peek("to"), &Arg::Missing);
    assert_eq!(unread(step), ["from", "to"]);
    let to = step.arg("to").call().expect("a call");
    assert_eq!(unread(step), ["from", "if"]);
    to.pass_over("if");
    step.pass_over("from");
    assert!(unread(step).is_empty());
    assert!(unread(&step.clone()).is_empty(), "copies share what was read");
}

#[test]
fn every_constructor_fits_the_record_of_what_was_read() {
    let most = table().classes().iter().flat_map(|class| &class.constructors);
    let most = most.map(|constructor| constructor.parameters.len()).max();
    assert!(most.is_some_and(|most| most <= 32), "{most:?}");
}
