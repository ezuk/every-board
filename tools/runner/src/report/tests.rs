use super::*;

fn sources(files: &[(&'static str, &str)]) -> Sources {
    let read = |&(name, text): &(&'static str, &str)| (name, Source::parse(text, name.into()));
    Sources(files.iter().map(read).collect())
}

/// What a column says about a game.
fn say(sources: &Sources, title: &str, game: &str) -> String {
    let columns = columns(sources);
    columns.iter().find(|column| column.title == title).unwrap().state(game).text()
}

#[test]
fn everything_is_unknown_before_a_check_has_run() {
    let none = sources(&[]);
    for column in columns(&none) {
        assert_eq!(column.state("a/A"), State::Unknown, "{}", column.title);
    }
}

#[test]
fn java_counts_if_it_replays_or_plays_a_game() {
    let sources = sources(&[
        ("games.tsv", "a/A\tOK\t9\t-\t2\t36\tOK:374\nb/B\tOK\t9\t-\t1\t0\tno-trial\nc/C\tERROR\n"),
        ("records.tsv", "b/B\tdefault\t1\t60\t12\tover\tagrees\n"),
    ]);
    assert_eq!(say(&sources, "Java", "a/A"), "yes: Java replays its recordings");
    assert_eq!(say(&sources, "Java", "b/B"), "yes: Java plays it at random");
    assert_eq!(say(&sources, "Java", "c/C"), "upstream failure");
    assert_eq!(say(&sources, "Java", "d/D"), "unknown");
}

#[test]
fn a_difference_or_a_missing_check_keeps_a_game_from_passing() {
    let score = "a/A\tyes\tyes\tyes\tyes\tyes\nb/B\tyes\tyes\tmove 3 differs\tyes\tneeds match\n\
                 c/C\tyes\tyes\tyes\tyes\tyes\nd/D\tyes\tyes\tyes\tyes\tyes\n";
    let records = "a/A\tdefault\t1\t60\t12\tover\tagrees\na/A\toption B/1\t1\t15\t15\tcapped\tagrees\n\
                   c/C\tdefault\t1\t60\t0\t-\tsetup: 1 moves\n\
                   d/D\tdefault\t1\t60\t0\tJava: no pieces\tagrees\n";
    let sources = sources(&[("score.tsv", score), ("records.tsv", records)]);
    assert_eq!(say(&sources, "first position", "a/A"), "yes: 2 choices");
    assert_eq!(say(&sources, "every turn", "a/A"), "yes: 27 turns of 2 plays");
    assert_eq!(say(&sources, "Rust", "b/B"), "no: move 3 differs");
    assert_eq!(say(&sources, "every turn", "b/B"), "no: move 3 differs");
    assert_eq!(say(&sources, "first position", "b/B"), "unknown");
    assert_eq!(say(&sources, "first position", "c/C"), "no: default: setup: 1 moves");
    assert_eq!(say(&sources, "every turn", "d/D"), "upstream failure: no pieces");
}

#[test]
fn an_ending_that_no_recording_has_needs_a_play_of_its_own() {
    let score = "a/A\tyes\tyes\tyes\nb/B\tyes\tyes\tyes\nc/C\tyes\tyes\tyes\n";
    let missing = "b/B\twinner\t\nc/C\twinner\tnatural end\n";
    let known = "# game, what is missing, state, evidence\nb/B\twinner\tplayed\tfile\n\
                 c/C\twinner\tplayed\tfile\nc/C\tnatural end\topen\tno idea\n";
    let without = sources(&[("score.tsv", score)]);
    assert_eq!(say(&without, "endings", "a/A"), "unknown");
    let some = sources(&[("score.tsv", score), ("missing endings", missing)]);
    assert_eq!(say(&some, "endings", "a/A"), "yes: in its recordings");
    assert_eq!(say(&some, "endings", "b/B"), "unknown");
    let all = sources(&[("score.tsv", score), ("missing endings", missing), ("endings", known)]);
    assert_eq!(say(&all, "endings", "b/B"), "yes: winner played");
    assert_eq!(say(&all, "endings", "c/C"), "unknown");
}

#[test]
fn a_game_passes_in_the_apps_if_every_recording_and_browser_does() {
    let passes =
        r#"{"game":"a/A","recording":"1","match":true,"display":true,"touch":true,"problem":""}"#;
    let fails = r#"{"game":"a/A","recording":"2","match":true,"display":true,"touch":false,"problem":"move 3"}"#;
    let header = r#"{"format":2,"tests":"5","build":"d"}"#;
    let started = r#"{"game":"a/A","recording":"2","started":true}"#;
    let good = format!("{header}\n{passes}\n{started}\n");
    let bad = format!("{header}\n{passes}\n{fails}\n");
    let one = sources(&[("report-web-chromium.jsonl", &good), ("report-ios.jsonl", &bad)]);
    assert_eq!(say(&one, "website", "a/A"), "yes: 1 recordings");
    assert_eq!(say(&one, "browser engine", "a/A"), "yes");
    assert_eq!(say(&one, "iPhone simulator", "a/A"), "no: move 3");
    assert_eq!(say(&one, "iPhone", "a/A"), "unknown");
    let two = [("report-web-chromium.jsonl", &*good), ("report-web-webkit.jsonl", &*bad)];
    assert_eq!(say(&sources(&two), "website", "a/A"), "no: move 3");
}

#[test]
fn the_computer_and_long_plays_have_words_for_what_did_not_happen() {
    let computer = "a/A\tpasses\t6\t0\t0\t0\t1055\t20\nb/B\tpeople only: Nobody takes turns\n";
    let plays = "a/A\tdefault\t1\t300\t300\tcapped\tagrees\t1a\na/A\tdefault\t2\t300\t9\tover\tagrees\t1a\n\
                 b/B\tdefault\t1\t300\t5\tJava: timeout\tagrees\t1a\n";
    let sources = sources(&[("computer.tsv", computer), ("plays.tsv", plays)]);
    assert_eq!(say(&sources, "computer", "a/A"), "yes: chose in 1055 ms");
    assert_eq!(say(&sources, "computer", "b/B"), "unsupported: Nobody takes turns");
    assert_eq!(say(&sources, "long plays", "a/A"), "yes: 2 plays, 1 capped, 0 too slow in Java");
    assert_eq!(say(&sources, "long plays", "b/B"), "timeout");
}
