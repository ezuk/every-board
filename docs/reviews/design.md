# Design review

Done on 25 December 2026, by someone who wrote none of the code, on `rules-merge` at 7a2b17b8. It is the first one that is written down. The plan asks for it after phases 1 and 3 and at 25, 50, 75 and 90% of the games. Those moments passed without one, so this review stands for all of them, with all 1,296 games matching.

**Verdict:** the design holds. One engine does the work, both apps are thin, and a rule is one enum variant with two short functions. Nothing found needs a new shape. What hurts a newcomer is a handful of long functions, a few things said twice, and tables that ask about rules by name and keep silent about one they do not know.

## The questions

**Is one new rule easy to add? Yes, with one trap.** A made-up `(spread <sites>)`, the most steps between two sites of a set, took 31 lines in three files, 11 of them its test:

| Where | What |
|---|---|
| `data/language.txt` | its name, its class and its arguments (3 lines) |
| `rules/int/near.rs` | a variant, an arm in `eval`, a function, an arm in `build` |
| `rules/tests/lines.rs` | a game that is won by it |

The compiler notices a missing arm in `eval`, and a game that needs a missing arm in `build` is refused by name. The trap is four tables that know constructs by name and stay silent: `game/flags.rs`, `game/carried.rs`, `rules/kept.rs` and `game/display.rs`. `ARCHITECTURE.md` said that the compiler finds everything. It now lists the tables. Also, `language.txt` is made from Java, so a construct that Java lacks would need a second file next to it. Nobody needs one yet.

**Are errors understandable? Mostly.** 25 broken games were opened. 17 answers name the mistake and its line and column, such as "'Emtpy' is not a word of the language. Did you mean 'Empty'?" or "(result ...) is missing 'result': one of Abandon, Crash, Draw, Loss, Tie, Win". None speaks of Java. `crates/ludii-app/tests/broken_files.rs` now keeps 19 such mistakes. The other eight answers:

- An unclosed bracket or quote (4) is reported where the reader gave up, often far from the mistake. The branch `author-tool` repairs this.
- A mistake in how a definition is used (2) points into the definition's own file. The author's line is known (`ExpandedText::used_at`), and the apps should give it as well.
- A piece for a third player in a game for two, or a second player without pieces (2), opens without a word. What Java does with them was not tried.

**Can the search run without a browser or a phone? Yes.** `ludii-ai` depends on `ludii-core` alone (`cargo tree -p ludii-ai`), and `ludii duel` and `ludii check computer` run it in a terminal.

**Are copies intentional? Yes.** A `Play` is a set of shared parts, and one is copied only when it changes. `crates/ludii-app/tests/independence.rs` shows that copies, previews, stopped moves and dice do not touch each other. The 113 calls of `clone` in rules, play, state and search were read: they copy a shared pointer, one move or a list of sites. A whole position is copied only where somebody looks ahead: `rules/context.rs` and the search.

**Are WASM and Swift confined to their adapters? Yes.** `ludii-wasm` has 23 lines and `ludii-swift` 174. No other crate names a platform: `git grep 'cfg(' crates` finds only `test` and the feature `testing`.

**Does either app decide something that Rust should? One thing did, and is repaired.** The website chose the place that a finger near a small one means. The iPhone app left that to the engine, which also knows about stacks and outlines. Now both send how far a finger reaches. Apart from that the apps read what the engine says (`computer`, `over`, `passTo`, `choices`, `use`) and decide only about layout, zoom, light and dark, and how long the computer may think.

**Does anything mirror Java's classes without need? No.** Java's class names appear as names of constructs only. The rules are enums by kind of value.

| Inspected | Found |
|---|---|
| Public docs | Required by a lint in every crate |
| Lint exemptions | 11, each for one item and with a reason. One that had expired hid dead code, and is gone |
| Errors | One type with a kind, step, sentence and place. It becomes the answer for the apps in one `From` in `engine/reply.rs` |
| Dependencies | `libm`, `serde` (`derive`, `rc`), `serde_json`, `wasm-bindgen`. One feature of our own, `testing` |
| Panics | Clippy with `expect_used`, `panic` and `unreachable` finds two `expect` outside tests, both in `session/view.rs` (below). No `unwrap` |
| Indexing | 853 places in five crates, most in board geometry over the engine's own lists. They are tested by 400 damaged texts, 1,000 odd boards and games played at random. The branch for the release adds `tests/damaged.rs`, which opens and plays damaged games as well |
| Unsafe | Forbidden, but for `ludii-swift`, where each block says why it is safe |

## Repaired

Behaviour stays the same, but for the finger on the website.

1. The runner had its own way to load games. It now uses `ludii_app::load`, so the checks test what players get.
2. The comparison of call trees for every option with Java was dead code. It is `ludii check language choices` now.
3. The website leaves it to the engine which place a finger means. A browser test touches between the points of a Go board on a phone.
4. `ludii art` had the Java folder written into it, and now follows `LUDII` like the rest.
5. A new test opens files with the mistakes that authors make.
6. Long functions in small steps: `board/topology/build.rs`, `board/generate/concentric.rs`, `equipment/items.rs`, `art.rs`.
7. Files that did several things, now split by thing: `board/operate`, `check_state`.
8. Said twice, now once: joining neighbours in four board generators, "was this argument given" (`Call::given`, `Arg::is_given`), the error for left out features (`Error::unsupported`).
9. A name that misled: `topology::Layout` numbered things, and is `Numbering`.
10. Comments that no longer held, in five places, and how to add a construct in `ARCHITECTURE.md`.

The engine from before and after gives the same rules, stored positions, pages, pieces, boards, flags and file of games for all 1,296 games. The call trees of all 6,275 games with their choices are those of Java. 78 tests in Chromium play the website built from this state.

## Left, in order of use to the next reader

These files are being changed by others, so each repair is written out for after the join.

1. **`game/flags.rs`, `carried.rs`, `kept.rs`, `rules/build.rs`, `rules/sites/near/mod.rs`:** replace the two `is_given` functions, the closures `given` and every `!= Arg::Missing` by `call.peek(name).is_given()` and `call.given()`. In `flags.rs`, make the closure `when`, written in `own` and again in `moves`, a function.
2. **`rules/build.rs`:** `unsupported` and `unread` should use `Error::unsupported(feature)`.
3. **`session/view.rs`:** give `Loaded` one list of games with their looks instead of `game` and `looks` side by side. Both `expect` go away, and `expect_used` and `panic` can join the lints in `Cargo.toml`.
4. **`rules/condition/line.rs`:** `in_sites` and `in_puzzle` walk along a radial and then its opposite in the same words (from "let mut count = 1"). Give them one `both_ways(radial, step)`.
5. **`rules/moves/leap.rs` and `step.rs`:** both begin by finding the start site and leaving if there is none. Move that to `From::start(ctx) -> Option<(SiteType, i32)>`.
6. **`rules/int/mod.rs`:** `build` asks five families one after the other with `if let Some`. A list of their `build` functions and `find_map` says it once.
7. **`rules/moves/set.rs` line 249:** `Move { ..Move { actions, ..Move::new(first) } }` has one layer too many.
8. **`play/change.rs` and `rules/moves/sow.rs`:** the same `index(i32) -> usize`. Keep the first and make it `pub(crate)`.
9. **`play/notation.rs`:** `write_action` is never used: remove it. `fields` (166 lines) should be one function for each group of actions.
10. **Long functions:** `condition/played.rs` `eval` (144 lines), `game/flags.rs` `own` (115), `take_back.rs` `way_back` (114), `scene/piece/dice.rs` `native` (101). One function for each arm that has more than five lines.
11. **`engine/reply.rs`:** `Played` is the answer to every command, also to `hello`. Call it `Answer`. `command::Source` shares its name with two other types and is imported as `ChanceSource` everywhere: give it that name.
12. **Tests:** `rules/tests/mod.rs` and `game/tests/mod.rs` each define `First` and a way to compile a text. One module of helpers is enough. `ignores_places_and_players_that_do_not_exist` in `play/change.rs` only shows that nothing panics: compare the position before and after.

Two kinds of `NoChance` look like a repetition and are not: one of them notes whether it was asked.
