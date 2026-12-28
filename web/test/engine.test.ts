/** The client and the table, with an engine that the test answers for. */
import assert from 'node:assert/strict';
import test from 'node:test';

import {
  EngineClient,
  EngineError,
  EngineLost,
  type Port,
  type ToWorker,
} from '../src/engine/client.ts';
import { Table } from '../src/app/table.ts';
import type { View } from '../src/engine/protocol.ts';
import type { Stored } from '../src/app/storage.ts';

interface Command {
  op: string;
  request: number;
  [field: string]: unknown;
}

/** Makes Workers that answer by `answer`, at once. Returning nothing means no answer. */
function workers(answer: (command: Command, port: number) => object | undefined) {
  const made: { port: Port; ended: boolean }[] = [];
  const start = () => {
    const entry = { ended: false } as { port: Port; ended: boolean };
    const number = made.length;
    entry.port = {
      onmessage: null,
      onerror: null,
      terminate: () => (entry.ended = true),
      postMessage(message: ToWorker) {
        queueMicrotask(() => {
          if (entry.ended) return;
          if (message.is === 'start') return entry.port.onmessage?.({ data: { is: 'ready' } });
          const command = JSON.parse(message.text) as Command;
          const reply = answer(command, number);
          if (!reply) return;
          const text = JSON.stringify({ v: 1, request: command.request, ...reply });
          entry.port.onmessage?.({ data: { is: 'answer', text } });
        });
      },
    };
    made.push(entry);
    return entry.port;
  };
  return { made, start };
}

const fine = (result: object) => ({ ok: true, result });
const refused = (kind: string) => ({ ok: false, error: { kind, message: kind } });
const TIMING = { slow: 1000, limit: 5000 };

test('sends commands one at a time and reports what is refused', async (t) => {
  const seen: string[] = [];
  const { start } = workers((command) => {
    seen.push(command.op);
    return command.op === 'library' ? refused('missing') : fine({ is: 'hello' });
  });
  const client = new EngineClient(start, 'pack', TIMING);
  t.after(() => client.close());
  const [first, second] = await Promise.allSettled([
    client.send('hello', {}),
    client.send('library', {}),
  ]);
  assert.equal(first.status, 'fulfilled');
  assert.ok(second.status === 'rejected' && second.reason instanceof EngineError);
  assert.deepEqual(seen, ['hello', 'library']);
});

test('stopping ends the Worker, and the next one answers', async (t) => {
  const { made, start } = workers((command, port) =>
    port === 0 && command.op === 'hello' ? undefined : fine({ is: 'hello' }),
  );
  const client = new EngineClient(start, 'pack', TIMING);
  t.after(() => client.close());
  const waiting = client.send('hello', {});
  await new Promise(setImmediate);
  const generation = client.generation;
  client.stop();
  await assert.rejects(waiting, (error) => error instanceof EngineLost && error.why === 'stopped');
  assert.ok(client.generation > generation);
  assert.ok(made[0]?.ended);
  await client.send('hello', {});
  assert.equal(made.length, 2);
});

const view = (revision: number, more: Partial<View> = {}): View => ({
  revision,
  status: '',
  notes: [],
  mover: 1,
  you: null,
  over: false,
  computer: false,
  players: [],
  passTo: null,
  scene: { complete: true, zoom: 4, panels: [], drawings: [] },
  choices: [],
  picked: false,
  canUndo: false,
  canRedo: false,
  decisions: revision,
  ...more,
});

const stored: Stored = {
  key: 'k',
  name: 'G',
  game: 'g',
  over: false,
  updated: 0,
  save: {
    version: 1,
    name: 'G',
    game: { pack: 'g' },
    options: [],
    ruleset: null,
    seats: [],
    map: '',
    dice: '',
    decisions: [],
  },
};

/** An engine whose game counts its moves, and in which every second one is the computer's. */
function game(lose: () => boolean, computer = false) {
  const ops: string[] = [];
  let made = 0;
  let revision = 0;
  const { start } = workers((command) => {
    ops.push(command.op);
    if (command.op === 'save') return fine({ is: 'save', save: stored.save });
    if (command.op === 'close') return fine({ is: 'done' });
    if (command.op === 'think' && !command['finish'])
      return fine({ is: 'thinking', playouts: 1, done: false });
    if (command.op === 'touch' && lose()) return refused('broken');
    if (command.op === 'touch' || command.op === 'think') made++;
    if (command.op === 'undo') made--;
    if (command.op !== 'restore') revision++;
    const more = { decisions: made, computer: computer && made % 2 === 1 };
    return fine({ is: 'view', session: 1, name: 'G', view: view(revision, more) });
  });
  return { ops, client: new EngineClient(start, 'pack', TIMING) };
}

const forget = { put: () => Promise.resolve() };

/** A clock that runs much faster than real time. */
const quick = () => {
  let now = 0;
  return () => (now += 200);
};

test('every move is saved before the next one', async (t) => {
  const { ops, client } = game(() => false);
  t.after(() => client.close());
  const kept: Stored[] = [];
  const table = new Table(client, { put: (each) => Promise.resolve(kept.push(each)) }, stored);
  await table.start();
  await table.touch(0, { x: 1, y: 1 }, 1);
  assert.deepEqual(ops, ['restore', 'save', 'touch', 'save']);
  assert.equal(kept.length, 2);
});

test('a lost engine is started again from the last save', async (t) => {
  let fail = true;
  const { ops, client } = game(() => fail);
  t.after(() => client.close());
  const table = new Table(client, forget, stored);
  await table.start();
  await table.touch(0, { x: 1, y: 1 }, 1);
  assert.match(table.state.value.notice, /restored from the last save/);
  assert.equal(ops.at(-1), 'restore');
  fail = false;
  await table.touch(0, { x: 1, y: 1 }, 1);
  assert.equal(table.state.value.view?.revision, 1);
});

test('coordinates are asked for again whenever a session is set up', async (t) => {
  const { ops, client } = game(() => false);
  t.after(() => client.close());
  const table = new Table(client, forget, stored, { coordinates: true });
  await table.start();
  client.stop();
  await table.touch(0, { x: 1, y: 1 }, 1);
  assert.deepEqual(ops, ['restore', 'view', 'save', 'restore', 'view', 'touch', 'save']);
});

test('a session of an engine that was ended elsewhere is restored before it is used', async (t) => {
  const { ops, client } = game(() => false);
  t.after(() => client.close());
  const table = new Table(client, forget, stored);
  await table.start();
  client.stop();
  await table.touch(0, { x: 1, y: 1 }, 1);
  assert.deepEqual(ops.slice(2), ['restore', 'touch', 'save']);
});

test('two touches at the same moment count once', async (t) => {
  const { ops, client } = game(() => false);
  t.after(() => client.close());
  const table = new Table(client, forget, stored);
  await table.start();
  await Promise.all([
    table.touch(0, { x: 1, y: 1 }, 1),
    table.touch(0, { x: 1, y: 1 }, 1),
    table.undo(),
  ]);
  assert.deepEqual(ops, ['restore', 'save', 'touch', 'save']);
});

test('a move is stored even if the player leaves at once', async (t) => {
  const { ops, client } = game(() => false);
  t.after(() => client.close());
  const kept: Stored[] = [];
  const table = new Table(client, { put: (each) => Promise.resolve(kept.push(each)) }, stored);
  await table.start();
  void table.touch(0, { x: 1, y: 1 }, 1);
  await table.leave();
  assert.deepEqual(ops, ['restore', 'save', 'touch', 'save', 'close']);
  assert.equal(kept.length, 2);
});

test('a deleted game is not stored again', async (t) => {
  const { client } = game(() => false);
  t.after(() => client.close());
  const kept: Stored[] = [];
  const table = new Table(client, { put: (each) => Promise.resolve(kept.push(each)) }, stored);
  await table.start();
  const touch = table.touch(0, { x: 1, y: 1 }, 1);
  table.delete();
  await touch;
  await table.leave();
  assert.equal(kept.length, 1);
});

test('says when a change could not be stored, until one can', async (t) => {
  const { client } = game(() => false);
  t.after(() => client.close());
  let full = true;
  const put = () => (full ? Promise.reject(new Error('full')) : Promise.resolve());
  const table = new Table(client, { put }, stored);
  await table.start();
  assert.equal(table.state.value.unsaved, true);
  full = false;
  await table.touch(0, { x: 1, y: 1 }, 1);
  assert.equal(table.state.value.unsaved, false);
});

test('a damaged save is refused before the engine sees it', async (t) => {
  const { ops, client } = game(() => false);
  t.after(() => client.close());
  const damaged = { ...stored, save: null as unknown as Stored['save'] };
  const table = new Table(client, forget, damaged);
  await table.start();
  assert.match(table.state.value.problem?.message ?? '', /damaged/);
  assert.deepEqual(ops, []);
});

test('the computer moves after about a second of thinking', async (t) => {
  const { ops, client } = game(() => false, true);
  t.after(() => client.close());
  const table = new Table(client, forget, stored, { now: quick() });
  await table.start();
  await table.touch(0, { x: 1, y: 1 }, 1);
  assert.equal(table.state.value.view?.decisions, 2);
  assert.equal(table.state.value.thinking, false);
  assert.ok(ops.filter((op) => op === 'think').length > 1);
  assert.equal(ops.at(-1), 'save');
});

test('a computer with nothing left to find out waits without working', async (t) => {
  const thoughts: unknown[] = [];
  const { start } = workers((command) => {
    if (command.op === 'save') return fine({ is: 'save', save: stored.save });
    if (command.op === 'think') thoughts.push(command['finish']);
    if (command.op === 'think' && !command['finish']) {
      return fine({ is: 'thinking', playouts: 0, done: true });
    }
    const made = thoughts.length ? 1 : 0;
    return fine({
      is: 'view',
      session: 1,
      name: 'G',
      view: view(made, { computer: !made }),
    });
  });
  const client = new EngineClient(start, 'pack', TIMING);
  t.after(() => client.close());
  let now = 0;
  const waits: number[] = [];
  const pause = (time: number) => {
    waits.push(time);
    now += time;
    return Promise.resolve();
  };
  const table = new Table(client, forget, stored, { now: () => now, pause });
  await table.start();
  assert.equal(table.state.value.view?.decisions, 1);
  assert.deepEqual([thoughts, waits], [[false, true], [1000]]);
});

test('a game is kept with a picture of how it stands', async (t) => {
  const { start } = workers((command) =>
    command.op === 'save'
      ? fine({ is: 'save', save: stored.save, picture: { width: 4, height: 3, shapes: [] } })
      : fine({ is: 'view', session: 1, name: 'G', view: view(1) }),
  );
  const client = new EngineClient(start, 'pack', TIMING);
  t.after(() => client.close());
  const kept: Stored[] = [];
  const table = new Table(client, { put: (each) => Promise.resolve(kept.push(each)) }, stored);
  await table.start();
  assert.deepEqual(kept.at(-1)?.picture, { width: 4, height: 3, shapes: [] });
});

test('each move of the computer starts with little work, however quick the last one was', async (t) => {
  const steps: { move: number; work: number }[] = [];
  let move = 0;
  const { start } = workers((command) => {
    if (command.op === 'save') return fine({ is: 'save', save: stored.save });
    if (command.op === 'think') {
      steps.push({ move, work: Number(command['work']) });
      if (!command['finish']) return fine({ is: 'thinking', playouts: 1, done: false });
      move++;
    }
    const more = { decisions: move, computer: move < 3 };
    return fine({ is: 'view', session: 1, name: 'G', view: view(move, more) });
  });
  const client = new EngineClient(start, 'pack', TIMING);
  t.after(() => client.close());
  // Every step takes a single millisecond, as when there is only one move.
  let now = 0;
  const table = new Table(client, forget, stored, { now: () => ++now });
  await table.start();
  assert.equal(table.state.value.view?.decisions, 3);
  const first = [0, 1, 2].map((each) => steps.find((step) => step.move === each)?.work);
  assert.deepEqual(first, [20_000, 20_000, 20_000]);
  for (const [at, step] of steps.entries()) {
    const before = steps[at - 1];
    if (before?.move === step.move) assert.ok(step.work <= 4 * before.work);
  }
});

test('taking back to a turn of the computer waits until it is told to go on', async (t) => {
  const { client } = game(() => false, true);
  t.after(() => client.close());
  const table = new Table(client, forget, stored, { now: quick() });
  await table.start();
  await table.touch(0, { x: 1, y: 1 }, 1);
  await table.undo();
  assert.deepEqual([table.state.value.paused, table.state.value.view?.decisions], [true, 1]);
  await table.resume();
  assert.deepEqual([table.state.value.paused, table.state.value.view?.decisions], [false, 2]);
});

test('says whether an engine broke or never loaded', async (t) => {
  const why = async (client: EngineClient) => {
    t.after(() => client.close());
    const error: unknown = await client.send('hello', {}).catch((lost: unknown) => lost);
    return error instanceof EngineLost ? error.why : error;
  };
  const { start } = workers(() => refused('broken'));
  assert.equal(await why(new EngineClient(start, 'pack', TIMING)), 'broken');
  const unloaded = () => {
    const port: Port = {
      onmessage: null,
      onerror: null,
      postMessage: () =>
        setImmediate(() => port.onmessage?.({ data: { is: 'failed', message: 'offline' } })),
      terminate: () => {},
    };
    return port;
  };
  assert.equal(await why(new EngineClient(unloaded, 'pack', TIMING)), 'unloaded');
});

test('an answer of an engine that was replaced is dropped', async (t) => {
  const { made, start } = workers((command, port) =>
    port === 0 ? undefined : fine({ is: 'hello', games: command.request }),
  );
  const client = new EngineClient(start, 'pack', TIMING);
  t.after(() => client.close());
  const lost = client.send('hello', {});
  lost.catch(() => {});
  await new Promise(setImmediate);
  client.stop();
  await assert.rejects(lost);
  const next = client.send('hello', {});
  made[0]?.port.onmessage?.({ data: { is: 'answer', text: '{"ok":true,"result":"late"}' } });
  assert.deepEqual(await next, { is: 'hello', games: 2 });
});

const SOON = { slow: 5, limit: 40 };

test('a Worker that never answers is ended without being asked, and the game restored', async (t) => {
  const seen: string[] = [];
  const { made, start } = workers((command, port) => {
    seen.push(command.op);
    return port === 0 && command.op === 'hello' ? undefined : fine({ is: 'hello' });
  });
  const client = new EngineClient(start, 'pack', SOON);
  const slow: boolean[] = [];
  client.onSlow = (value) => slow.push(value);
  t.after(() => client.close());
  await assert.rejects(client.send('hello', {}), { why: 'broken' });
  assert.ok(made[0]?.ended);
  // The player was offered to stop it, and the offer was taken back.
  assert.ok(slow.includes(true));
  assert.equal(slow.at(-1), false);
  await client.send('hello', {});
  assert.equal(made.length, 2);
});

test('what waits behind a stopped command and names no session is still done', async (t) => {
  const { start } = workers((command, port) =>
    port === 0 && command.op === 'page' ? undefined : fine({ is: 'hello' }),
  );
  const client = new EngineClient(start, 'pack', TIMING);
  t.after(() => client.close());
  const results = Promise.allSettled([
    client.send('page', { game: { pack: 'a' }, options: [], ruleset: null }),
    client.send('save', { session: 1 }),
    client.send('library', {}),
  ]);
  await new Promise((done) => setTimeout(done, 5));
  client.stop();
  assert.deepEqual(
    (await results).map(({ status }) => status),
    ['rejected', 'rejected', 'fulfilled'],
  );
});
