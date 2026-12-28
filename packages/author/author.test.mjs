// Tests the package, and that it says the same as the native tool if that is built.

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import { ask, needs, run } from './index.mjs';

const root = fileURLToPath(new URL('../..', import.meta.url));
const examples = join(root, 'crates/ludii-author/tests');
const native = join(root, 'target/release/ludii');
const cli = join(root, 'packages/author/cli.mjs');
const read = (path) => readFileSync(path, 'utf8');
const crossing = { 'a.lud': read(join(examples, 'docs/crossing.lud')) };

test('a command names the files that it needs', () => {
  assert.deepEqual(needs(['test', 'a.lud', 'b.txt', '--with', 'c.def']).sort(), ['a.lud', 'b.txt', 'c.def']);
});

test('answers come as text and as objects', () => {
  const { code, text } = run(['read', 'a.lud'], crossing);
  assert.equal(code, 0);
  assert.match(text, /Crossing can be read/);
  const broken = ask(['read', 'a.lud'], { 'a.lud': read(join(examples, 'docs/broken.lud')) });
  assert.deepEqual(broken.findings.map(({ line }) => line), [4, 8, 19]);
  assert.equal(broken.findings[0].instead, 'square');
});

test('pictures come as bytes', () => {
  const png = run(['picture', 'a.lud', 'x.png'], crossing).file;
  assert.equal(png.name, 'x.png');
  assert.deepEqual([...png.content.slice(1, 4)], [...Buffer.from('PNG')]);
  const svg = Buffer.from(run(['picture', 'a.lud', 'x.svg'], crossing).file.content).toString();
  assert.match(svg, /^<svg /);
});

test('hostile files get an answer', () => {
  for (const text of ['', '('.repeat(200_000), '(not '.repeat(3_000), '\u0000\ufffd\ud83c\udfb2', '(game "x" 1..999999999)']) {
    assert.equal(run(['try', 'a.lud'], { 'a.lud': text }).code, 1);
  }
  assert.equal(run(['read', 'a.lud'], crossing).code, 0);
});

test('mistakes in a command are explained', () => {
  assert.equal(run(['sing', 'a.lud'], crossing).code, 2);
  assert.equal(run(['read', 'missing.lud']).code, 2);
  const { status, stderr } = spawnSync('node', [cli, 'read', 'missing.lud'], { encoding: 'utf8' });
  assert.equal(status, 2);
  assert.match(stderr, /missing\.lud/);
});

/** Files of many kinds: the examples, the typical mistakes, and every fiftieth game. */
function sample() {
  const inside = (folder, end) => readdirSync(folder, { recursive: true })
    .filter((name) => name.endsWith(end)).sort().map((name) => join(folder, name));
  const games = inside(join(root, 'games/lud'), '.lud').filter((_, index) => index % 50 === 7);
  return [...inside(join(examples, 'docs'), '.lud'), ...inside(join(examples, 'mistakes'), '.lud'), ...games];
}

test('the native tool says the same', { skip: !existsSync(native) }, () => {
  const same = (args) => {
    const theirs = spawnSync(native, args, { encoding: 'utf8', maxBuffer: 1 << 28 });
    const ours = spawnSync('node', [cli, ...args], { encoding: 'utf8', maxBuffer: 1 << 28 });
    assert.equal(ours.stdout, theirs.stdout, args.join(' '));
    assert.equal(ours.status, theirs.status, args.join(' '));
  };
  const small = ['--games', '3', '--computer', '1', '--work', '20', '--json'];
  const files = sample();
  assert.ok(files.length > 50);
  for (const file of files) {
    same(['try', file, ...small]);
  }
  const chess = join(root, 'games/lud/board/war/replacement/checkmate/chess/Chess.lud');
  same(['test', chess, join(examples, 'scenarios/chess.scenario')]);
  same(['compare', join(examples, 'docs/wrong.lud'), join(examples, 'docs/crossing.lud')]);
  const folder = mkdtempSync(join(tmpdir(), 'author-'));
  for (const kind of ['svg', 'png']) {
    const paths = ['ours', 'theirs'].map((name) => join(folder, `${name}.${kind}`));
    spawnSync('node', [cli, 'picture', chess, paths[0]]);
    spawnSync(native, ['picture', chess, paths[1]]);
    assert.ok(readFileSync(paths[0]).equals(readFileSync(paths[1])), kind);
  }
});
