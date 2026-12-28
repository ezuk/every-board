/**
 * Opens every game of the pack in the WASM engine, plays a few turns by touch and by name, and
 * reads each answer with the app's own descriptions.
 * Usage: node tools/sweep.ts [turns] [part of a name...]
 * Fails if any of them cannot be opened or played.
 */
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import init, { Engine } from '../engine/ludii.js';
import { reply, results } from '../src/engine/protocol.ts';
import type { Result, Results } from '../src/engine/protocol.ts';

const root = join(import.meta.dirname, '..');
await init({ module_or_path: readFileSync(join(root, 'engine/ludii_bg.wasm')) });
const pack = readFileSync(join(root, '../target/apps/pack.json'));
let engine = new Engine(pack);

const [turns = '6', ...parts] = process.argv.slice(2);
const seed = 'ab'.repeat(32);
let request = 0;

function ask(op: string, of: keyof Results, rest: object): { error?: string; result?: unknown } {
  const answer = engine.answer(JSON.stringify({ v: 1, request: ++request, op, ...rest }));
  const read = reply<unknown>(results[of]).read(JSON.parse(answer), op);
  if (read.ok) return { result: read.result };
  return { error: `${read.error?.kind}: ${read.error?.message}` };
}

const { games } = JSON.parse(pack.toString()) as { games: { id: string }[] };
const tally = new Map<string, string[]>();
const note = (what: string, id: string) => tally.set(what, [...(tally.get(what) ?? []), id]);
let slowest = { ms: 0, id: '' };

function play(id: string) {
  const game = { pack: id };
  const page = ask('page', 'page', { game, options: [], ruleset: null });
  if (page.error) note(`page ${page.error.split(':')[0]}`, id);
  const opened = ask('open', 'view', { game, options: [], ruleset: null, seats: [], seed });
  if (opened.error) return note(`open ${opened.error}`, id);
  const first = opened.result as Result<'view'>;
  const { session } = first;
  let { view } = first;
  let made = 0;
  for (; made < Number(turns) && !view.over; made++) {
    const which = { session };
    if (view.passTo !== null) view = (ask('look', 'view', which).result as Result<'view'>).view;
    const open = view.scene.panels.flatMap((panel, number) =>
      panel.spots.flatMap((spot, at) => (spot.use === 'open' ? [{ panel: number, spot: at }] : [])),
    );
    const choice = view.choices[made % Math.max(view.choices.length, 1)];
    const spot = open[made % Math.max(open.length, 1)];
    if (!spot && !choice) {
      note(view.computer ? 'computer to move' : 'nothing to do', `${id} after ${made}`);
      break;
    }
    const next = spot
      ? ask('pick', 'view', { ...which, ...spot })
      : ask('play', 'view', { ...which, choice: choice?.number });
    if (next.error) {
      note(`move ${next.error}`, `${id} after ${made}`);
      break;
    }
    ({ view } = next.result as Result<'view'>);
  }
  for (const [op, of] of [
    ['save', 'save'],
    ['history', 'history'],
  ] as const) {
    const found = ask(op, of, { session });
    if (found.error) note(`${op} ${found.error}`, id);
    else if (op === 'save') {
      const restored = ask('restore', 'view', { save: (found.result as Result<'save'>).save });
      if (restored.error) note(`restore ${restored.error}`, id);
      else ask('close', 'done', { session: (restored.result as Result<'view'>).session });
    }
  }
  ask('close', 'done', { session });
  note('opened', id);
}

for (const { id } of games) {
  if (parts.length && !parts.some((part) => id.includes(part))) continue;
  const began = performance.now();
  try {
    play(id);
  } catch (error) {
    note(`THROWN ${String(error).slice(0, 160)}`, id);
    // A trap leaves the engine unusable.
    engine = new Engine(pack);
  }
  const ms = performance.now() - began;
  if (ms > slowest.ms) slowest = { ms, id };
}

for (const [what, ids] of [...tally].sort((a, b) => b[1].length - a[1].length)) {
  console.log(`${ids.length}\t${what}\t${what === 'opened' ? '' : ids.slice(0, 4).join(' | ')}`);
}
const EXPECTED = ['opened', 'computer to move', 'nothing to do'];
if ([...tally.keys()].some((what) => !EXPECTED.includes(what))) process.exitCode = 1;
console.log(`slowest: ${slowest.id} ${Math.round(slowest.ms)} ms`);
