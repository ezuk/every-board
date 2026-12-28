// Tests the search script from outside, as a reader runs it. Run with: node --test docs/language/find.test.mjs
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const here = fileURLToPath(new URL(".", import.meta.url));

function find(folder, ...words) {
  const { status, stdout, stderr } = spawnSync(process.execPath, [join(folder, "find.mjs"), ...words], {
    encoding: "utf8",
    maxBuffer: 1 << 28,
  });
  return { status, text: stdout, stderr };
}

/** The titles of all entries, with the file each stands in. */
function titles() {
  const folder = join(here, "reference");
  return readdirSync(folder)
    .filter((file) => file !== "INDEX.md" && file !== "terms.md")
    .flatMap((file) => [...readFileSync(join(folder, file), "utf8").matchAll(/^## (.+)$/gm)].map(([, title]) => [title, file]));
}

test("prints the entry of a rule", () => {
  const { status, text } = find(here, "is Line");
  assert.equal(status, 0);
  assert.match(text, /^## is Line$/m);
  assert.match(text, /conditions-is\.md/);
  assert.match(text, /^Form/m);
});

test("prints several entries", () => {
  const { status, text } = find(here, "sow", "HopCapture");
  assert.equal(status, 0);
  assert.match(text, /^## sow$/m);
  assert.match(text, /HopCapture/);
});

test("finds every entry by its title", () => {
  const all = titles();
  assert.ok(all.length > 500, `${all.length} entries`);
  const { status, text } = find(here, ...all.map(([title]) => title));
  assert.equal(status, 0);
  const found = new Set([...text.matchAll(/^## (.+)$/gm)].map(([, title]) => title));
  assert.deepEqual(all.filter(([title]) => !found.has(title)), []);
});

test("finds the sections about the parts of a file", () => {
  for (const [word, title] of [["option", "Options"], ["define", "Definitions"], ["useFor", "Rulesets"], ["#1", "Definitions"]]) {
    const { status, text } = find(here, word);
    assert.equal(status, 0, word);
    assert.ok(text.includes(`## ${title}\n(GRAMMAR.md)`), word);
  }
});

test("takes names that are written a little differently", () => {
  for (const [word, title] of [["isLine", "is Line"], ["hop capture", '"HopCapture"'], ["(gt 3", null], ["gt", ">"], ["notEqual", "!="]]) {
    const { status, text } = find(here, word);
    assert.equal(status, title ? 0 : 1, word);
    if (title) assert.ok(text.startsWith(`## ${title}\n`), word);
  }
});

test("searches from the start of a word", () => {
  const { text } = find(here, "--about", "capture hop");
  assert.match(text, /"HopCapture"/);
  assert.doesNotMatch(find(here, "gte").text, /length/);
});

test("searches the texts", () => {
  const { status, text } = find(here, "--about", "opposite hole");
  assert.equal(status, 0);
  assert.match(text, /Opposite/);
});

test("answers in the words of rulebooks", () => {
  const questions = {
    "forced capture": "priority",
    "pie rule": "swap",
    "win by capturing the king": "no Pieces",
    "move twice in one turn": "moveAgain",
    "three in a row": "is Line",
  };
  for (const [question, name] of Object.entries(questions)) {
    const { status, text } = find(here, "--about", question);
    assert.equal(status, 0, question);
    assert.ok(text.split("\n\n")[0].includes(`${name} (`), `${question}: ${text.slice(0, 400)}`);
  }
});

test("says when there is nothing", () => {
  assert.equal(find(here, "no such rule at all").status, 1);
});

test("works in a folder of its own", () => {
  const folder = mkdtempSync(join(tmpdir(), "language-"));
  try {
    cpSync(join(here, "find.mjs"), join(folder, "find.mjs"));
    cpSync(join(here, "reference"), join(folder, "reference"), { recursive: true });
    assert.match(find(folder, "is Line").text, /^## is Line$/m);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
