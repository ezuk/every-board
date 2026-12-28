// Uses the skill for authors of games in a folder of its own, away from the repository.
// Usage: tools/skill.sh, then node --test tools/skill.test.mjs

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { after, before, test } from 'node:test';

const NAME = 'ludii-game-author';
const PACKED = new URL(`../target/skill/${NAME}/`, import.meta.url);
let folder;
let skill;

before(() => {
  folder = mkdtempSync(join(tmpdir(), 'skill-'));
  skill = join(folder, NAME);
  cpSync(PACKED, skill, { recursive: true });
});

after(() => rmSync(folder, { recursive: true, force: true }));

/** Runs a script of the skill. Nothing but Node is in reach. */
function node(script, ...args) {
  const options = { cwd: folder, encoding: 'utf8', env: { PATH: '' } };
  const { status, stdout, stderr } = spawnSync(process.execPath, [join(skill, script), ...args], options);
  return { status, text: stdout + stderr };
}

/** Every Markdown file of the skill. */
function documents() {
  const names = readdirSync(skill, { recursive: true });
  return names.filter((name) => name.endsWith('.md'));
}

test('the head of the skill says what it is for', () => {
  const text = readFileSync(join(skill, 'SKILL.md'), 'utf8');
  const [, head, body] = text.match(/^---\n([^]*?)\n---\n([^]*)$/);
  const { name, description } = Object.fromEntries(
    head.split('\n').map((line) => [line.slice(0, line.indexOf(':')), line.slice(line.indexOf(':') + 2)]),
  );
  assert.equal(name, NAME);
  assert.ok(description.length > 200 && description.length <= 1024, `${description.length} letters`);
  assert.ok(!/[<>]/.test(description));
  assert.ok(body.split('\n').length < 500);
});

test('every file that the texts name is there', () => {
  const missing = [];
  for (const name of documents()) {
    const text = readFileSync(join(skill, name), 'utf8');
    const language = join(skill, 'references/language');
    const near = [skill, dirname(join(skill, name)), language, join(language, 'recipes')];
    // A game that the guide makes up, or one of the many finished ones, is not a file of the skill.
    if (name.endsWith('checker.md')) continue;
    for (const [, path] of text.matchAll(/`(?:\.\.\/)?([\w./-]+\/[\w.-]+\.(?:md|mjs|lud)|[A-Z]\w+\.md)`/g)) {
      if (!near.some((from) => existsSync(join(from, path)))) missing.push(`${name}: ${path}`);
    }
  }
  assert.deepEqual(missing, []);
});

test('it needs nothing from outside and carries no links', () => {
  const kinds = readdirSync(skill, { recursive: true, withFileTypes: true });
  assert.deepEqual(kinds.filter((entry) => entry.isSymbolicLink()), []);
});

test('models are found by rule and by word, and shown', () => {
  const found = node('scripts/models.mjs', 'find', 'custodial', 'king', '--in', 'board/war', '--players', '2');
  assert.match(found.text, /^\d+ games have all of it/);
  assert.match(found.text, /Brandub \(board\/war\/custodial/);
  const shown = node('scripts/models.mjs', 'show', 'Hex');
  assert.equal(shown.status, 0);
  assert.match(shown.text, /\/\/ rules: /);
  assert.match(shown.text, /\(game "Hex"/);
  assert.equal(node('scripts/models.mjs', 'show', 'No Such Game').status, 1);
  const counts = node('scripts/models.mjs', 'families').text.matchAll(/: (\d+)$/gm);
  assert.equal([...counts].reduce((sum, [, count]) => sum + Number(count), 0), 1296);
});

test('rules are looked up', () => {
  const { status, text } = node('references/language/find.mjs', 'is Line');
  assert.equal(status, 0);
  assert.match(text, /^## is Line/m);
});

test('a file is read, tested, played and drawn', () => {
  const recipe = join(skill, 'references/language/recipes/step-capture');
  const files = [`${recipe}.lud`, `${recipe}.scenario`];
  assert.equal(node('scripts/ludii.mjs', 'read', files[0]).status, 0);
  assert.match(node('scripts/ludii.mjs', 'test', ...files).text, /went as expected/);
  const played = node('scripts/ludii.mjs', 'try', files[0], '--games', '5', '--computer', '1');
  assert.match(played.text, /5 games at random/);
  const picture = join(folder, 'step.png');
  assert.equal(node('scripts/ludii.mjs', 'picture', files[0], picture).status, 0);
  assert.equal(readFileSync(picture).subarray(1, 4).toString(), 'PNG');
});

test('a wrong file is refused with a place', () => {
  const file = join(folder, 'wrong.lud');
  writeFileSync(file, '(game "Wrong" (players 2) (equipment {(board (square 3))}) (rules (play (forEach Peace))))');
  const { status, text } = node('scripts/ludii.mjs', 'read', file);
  assert.equal(status, 1);
  assert.match(text, /line 1, column \d+: error/);
});

test('every recipe and pitfall goes as its scenarios say', () => {
  for (const kind of ['recipes', 'pitfalls']) {
    const folder = join(skill, 'references/language', kind);
    const names = readdirSync(folder).filter((name) => name.endsWith('.lud'));
    assert.ok(names.length >= 20, `${names.length} ${kind}`);
    for (const name of names) {
      const game = join(folder, name);
      const { status, text } = node('scripts/ludii.mjs', 'test', game, game.replace(/lud$/, 'scenario'));
      assert.equal(status, 0, `${name}\n${text}`);
    }
  }
});
