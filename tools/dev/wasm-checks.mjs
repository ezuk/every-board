// Checks the WASM engine in Node: that it numbers the board of every row of fixtures/boards.tsv
// as Java does, and that the files of fixtures/nasty end in an answer and leave it working.
//
// Usage: node tools/dev/wasm-checks.mjs <engine> <pack.json> [boards.tsv]
//
// <engine> is a folder that `TESTING=1 tools/build.sh web` wrote, normally web/engine.

import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const [engineFolder, packFile, boards] = process.argv.slice(2);
if (!packFile) {
  console.error("Usage: node wasm-checks.mjs <engine> <pack.json> [boards.tsv]");
  process.exit(2);
}
const fixture = boards ?? fileURLToPath(new URL("../../fixtures/boards.tsv", import.meta.url));
const bindings = await import(pathToFileURL(resolve(engineFolder, "ludii.js")).href);
bindings.initSync({ module: readFileSync(join(engineFolder, "ludii_bg.wasm")) });
const engine = new bindings.Engine(readFileSync(packFile));

let requests = 0;
const ask = (command) =>
  JSON.parse(engine.answer(JSON.stringify({ v: 1, request: (requests += 1), ...command })));

const rows = readFileSync(fixture, "utf8").split("\n").filter((line) => line && !line.startsWith("#"));
let wrong = 0;
for (const row of rows) {
  const [game, choice, digest] = row.split("\t");
  const answer = ask({ op: "board", game: { pack: game }, choice });
  if (answer.result?.digest === digest) continue;
  wrong += 1;
  console.log(`${game} [${choice}]: ${answer.error?.message ?? "differs from the accepted board"}`);
}
console.log(`${rows.length - wrong} of ${rows.length} boards agree`);

// The endless ones would run for hours. The tests that stop the engine have them.
const folder = new URL("../../fixtures/nasty/", import.meta.url);
const nasty = readdirSync(folder).filter((name) => !name.startsWith("endless"));
let broke = 0;
for (const name of nasty) {
  const file = { name, text: readFileSync(new URL(name, folder), "utf8") };
  try {
    const game = { own: { file, definitions: [] } };
    const answer = ask({ op: "open", game, seed: "01".repeat(32) });
    console.log(`${name}: ${answer.ok ? "opened" : answer.error.message}`);
    if (ask({ op: "hello" }).ok) continue;
    console.log(`${name}: the engine does not answer any more`);
  } catch (error) {
    // A trap leaves the instance unusable, so nothing after it counts.
    console.log(`${name}: the engine broke down: ${error.message}`);
    broke += nasty.length;
    break;
  }
  broke += 1;
}
process.exitCode = rows.length > 0 && nasty.length > 0 && wrong + broke === 0 ? 0 : 1;
