# Where everything comes from

What this repository contains that was not written for it, and how each part is made again. The upstream project is [Ludii](https://github.com/Ludeme/Ludii) by the Ludii team at Maastricht University, at commit `8ba67089` (version 1.3.14), licensed CC BY-NC-ND 4.0. Cameron Browne, who made Ludii, has allowed this version to use the source, the game files and the piece art. This project has the same licence (`NOTICE.md`). `docs/UPSTREAM.md` describes the checkout.

## Taken from Ludii

| Here | From upstream | Changed? | Made by | Shipped |
|---|---|---|---|---|
| `games/lud`, `games/def` | `Common/res/lud`, `Common/res/def` | No. Digests in `games/manifest.tsv` | `tools/pack.py` | Yes |
| `crates/ludii-app/src/scene/art.bin` | The outlines in `Common/res/img/svg` and the character tables of `ShogiType.java` and `XiangqiType.java` | Only the pictures a game can ask for, as compact outlines | `ludii art` | Yes |
| `crates/ludii-core/data/language.txt` | The constructors of the Java classes, with their checks | Extracted as a table | `tools/oracle/LanguageTable.java` | Yes |
| `fixtures/recordings` | `Player/res/random_trials`, a few small ones | No | `tools/fixtures.py` | No, tests only |
| `fixtures/traces` | What Ludii does with those games | Written by running it | `tools/oracle/golden.sh accept` | No, tests only |
| `fixtures/inventory.tsv` | The names, options and rulesets in the game files | Extracted | `ludii inventory accept` | No, tests only |
| Test vectors of the maths functions in `ludii-core` | Java's `StrictMath` | Written by running it | `tools/oracle/MathVectors.java` | No, tests only |

The engine follows the behaviour of the Java source, which `docs/java` describes. It is new code, not a translation.

Five of Ludii's pictures carry a note that they came from SVG Repo, without an author or a licence: `misc/wizard`, `misc/leaf`, `bugs/ant`, `bugs/snail` and `bugs/grasshopper`. They are not used any more, though earlier commits hold their outlines in `art.bin`. The pictures in `art/`, drawn for this project by `art/outline.py`, take their place under the same names.

Each game file names its own author, publisher, sources and credits, and both apps show them with the game. Files that a player opens are the player's own. They are never sent anywhere.

`fixtures/register.tsv` lists every fixture with its digest and origin. `tools/fixtures.py --check` compares them.

## Libraries

`Cargo.lock` pins every Rust library. The engine itself uses `libm` for its maths. The adapters add `serde` and `serde_json` for messages and `wasm-bindgen` for the browser. Their licences are MIT, or a choice that includes MIT. `unicode-ident`, which only runs while building, adds the Unicode licence.

## Fonts

Instrument Sans, Figtree and Gloock, under the SIL Open Font License. The website takes them from the `@fontsource` packages.
