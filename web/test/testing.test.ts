/** The parts of the all-games test with logic of their own. */
import assert from 'node:assert/strict';
import { test } from 'node:test';

import type { Scene } from '../src/engine/protocol.ts';
import { Kept } from '../src/testing/host.ts';
import { Judge } from '../src/testing/judge.ts';
import { Painter } from '../src/testing/paintable.ts';
import { digest, openTests, type Case } from '../src/testing/pack.ts';
import { count, hasPassed, header, Report, started, failed } from '../src/testing/report.ts';
import { run } from '../src/testing/run.ts';

const bytes = (text: string) => new TextEncoder().encode(text);

const recording = (game: string, name: string): Case => ({
  game,
  recording: name,
  options: [],
  chance: '',
  start: '0000000000000000',
  turns: [{ do: [[0, 1, 2]], digest: '0000000000000000' }],
  end: { over: false, status: '' },
});

/** A test pack in memory. `change` can spoil its index or files. */
function testPack(
  recordings = [recording('a', 'a_0'), recording('a', 'a_1'), recording('b', 'b_0')],
  change: (index: Record<string, unknown>, files: Map<string, string>) => void = () => {},
) {
  const text = recordings.map((each) => `${JSON.stringify(each)}\n`).join('');
  const files = new Map([['tests-000.jsonl', text]]);
  const index: Record<string, unknown> = {
    format: 2,
    protocol: 1,
    pack: digest(bytes('games')),
    games: 1296,
    recordings: recordings.length,
    files: [
      { name: 'tests-000.jsonl', digest: digest(bytes(text)), recordings: recordings.length },
    ],
  };
  change(index, files);
  files.set('index.json', JSON.stringify(index));
  const source = (name: string) => {
    const found = files.get(name);
    return found === undefined
      ? Promise.reject(new Error(`no ${name}`))
      : Promise.resolve(bytes(found));
  };
  return openTests(source, { digest: digest(bytes('games')), games: 1296 });
}

test('digests are FNV-1a over the bytes', () => {
  assert.equal(digest(bytes('')), 'cbf29ce484222325');
  assert.equal(digest(bytes('a')), 'af63dc4c8601ec8c');
  assert.equal(digest(bytes('foobar')), '85944171f73967e8');
});

test('a whole test pack is read', async () => {
  const pack = await testPack();
  assert.equal(pack.cases.length, 3);
  assert.deepEqual(pack.first.touch, { game: 'a', recording: 'a_0' });
  assert.deepEqual(
    [...(await pack.read(0))].map((each) => each.recording),
    ['a_0', 'a_1', 'b_0'],
  );
});

test('a test pack that is not whole is refused', async () => {
  const refused = async (
    why: RegExp,
    change: Parameters<typeof testPack>[1],
    recordings?: Case[],
  ) => assert.rejects(testPack(recordings, change), why);
  await refused(/another format/, (index) => (index.format = 1));
  await refused(/another format/, (index) => (index.protocol = 2));
  await refused(/another game pack/, (index) => (index.pack = digest(bytes('other'))));
  await refused(/of 1295 games/, (index) => (index.games = 1295));
  await refused(/changed/, (_, files) => files.set('tests-000.jsonl', ''));
  await refused(/not 4/, (index) => (index.recordings = 4));
  await refused(/does not hold/, (index) => {
    const [file] = index.files as { recordings: number }[];
    if (file) file.recordings = 2;
  });
  await refused(/holds 0 recordings/, () => {}, []);
  await refused(/there twice/, () => {}, [recording('a', 'a_0'), recording('a', 'a_0')]);
  await refused(/neither a touch/, () => {}, [
    { ...recording('a', 'a_0'), turns: [{ do: [[0, 1] as never], digest: '' }] },
  ]);
});

test('a digest that differs says whether another move was made', () => {
  const judged = (found: string) => {
    const judge = new Judge({ game: 'a', recording: 'a_0' });
    judge.part = 'move 3';
    judge.digest(found, '1111111122222222');
    const { match, touch, display, problem } = judge.outcome;
    return { match, touch, display, problem };
  };
  assert.deepEqual(judged('1111111122222222'), {
    match: true,
    touch: true,
    display: true,
    problem: '',
  });
  assert.deepEqual(judged('1111111100000000'), {
    match: false,
    touch: true,
    display: true,
    problem: 'move 3: the position has another digest',
  });
  assert.deepEqual(judged('0000000022222222'), {
    match: false,
    touch: false,
    display: true,
    problem: 'move 3: another move was made',
  });
});

test('a recording that stops without ever being shown is not displayed', () => {
  const judge = new Judge({ game: 'a', recording: 'a_0' });
  judge.stuck('open: no');
  assert.equal(judge.outcome.display, false);
  const shown = new Judge({ game: 'a', recording: 'a_0' });
  shown.shown = true;
  shown.stuck('move 1: no');
  assert.deepEqual([shown.outcome.match, shown.outcome.display], [false, true]);
});

const scene = (change: (scene: Scene) => void = () => {}, complete = true): Scene => {
  const made: Scene = {
    complete,
    zoom: 4,
    panels: [
      {
        kind: 'board',
        owner: 0,
        label: 'Board',
        width: 10,
        height: 10,
        backdrop: [{ path: 'M0 0L10 10Z', fill: '#ffffff' }],
        under: [],
        pieces: [{ drawing: 'disc', at: { x: 5, y: 5 }, size: 4 }],
        over: [],
        spots: [{ at: { x: 5, y: 5 }, reach: 3, label: 'A1', use: 'open' }],
      },
    ],
    drawings: [{ name: 'disc', shapes: [{ path: 'M0 0L1 1', fill: 'target' }] }],
  };
  change(made);
  return made;
};

test('a scene that cannot be painted is found', () => {
  const painter = () => new Painter((role) => role === 'target');
  const problem = (change: (scene: Scene) => void) => painter().problem(scene(change));
  const panel = (of: Scene) => of.panels[0] as Scene['panels'][number];
  assert.equal(
    problem(() => {}),
    '',
  );
  assert.match(
    problem((of) => (of.panels = [])),
    /nothing to paint/,
  );
  assert.match(
    problem((of) => (of.drawings = [])),
    /no drawing "disc"/,
  );
  assert.match(
    problem((of) => delete panel(of).backdrop),
    /no backdrop/,
  );
  assert.match(
    problem((of) => (panel(of).width = 0)),
    /no size/,
  );
  assert.match(
    problem((of) => (panel(of).under = [{ path: 'M NaN 0' }])),
    /outline/,
  );
  for (const path of ['', 'M0 0L1', 'M0 0L1 2 3', 'L1 1', 'M0 0l1 1', 'M0 0Linf 1', 'M0 0LNaN 1']) {
    assert.match(
      problem((of) => (panel(of).over = [{ path }])),
      /outline/,
    );
  }
  assert.equal(
    problem((of) => (panel(of).over = [{ path: 'M-0.5 0L1 1Q1 2 3 4C1 2 3 4 5.25 6ZM1 1' }])),
    '',
  );
  assert.match(
    problem(
      (of) => (panel(of).over = [{ path: 'M0 0', stroke: { ink: '#000000', width: Infinity } }]),
    ),
    /no width/,
  );
  assert.match(
    problem((of) => (panel(of).over = [{ path: 'M0 0', fill: 'glow' }])),
    /unknown colour "glow"/,
  );
  assert.match(
    problem((of) => (panel(of).spots = [{ at: { x: 1, y: 1 }, reach: 1, label: '', use: 'none' }])),
    /no place or label/,
  );
});

test('backdrops and drawings are kept until a complete scene', () => {
  const painter = new Painter(() => true);
  const later = (complete: boolean) =>
    scene((of) => {
      of.drawings = [];
      for (const panel of of.panels) delete panel.backdrop;
    }, complete);
  assert.equal(painter.problem(scene()), '');
  assert.equal(painter.problem(later(false)), '');
  assert.match(painter.problem(later(true)), /no drawing|no backdrop/);
});

const passing = (game: string, name: string) =>
  JSON.stringify({
    game,
    recording: name,
    match: true,
    display: true,
    touch: true,
    problem: '',
  });

test('a report is read back up to a cut off line', () => {
  const a = { game: 'a', recording: '1' };
  const b = { game: 'b', recording: '1' };
  const report = new Report([
    started(a, true),
    passing('a', '1'),
    started(b, true),
    started(b, false),
    started(b, true),
    started(b, true),
    '{"game":"c","rec',
  ]);
  assert.equal(report.done.size, 1);
  assert.equal(report.starts.get('b\n1'), 2);
});

test('of two outcomes of a recording the first counts', () => {
  const failure = JSON.stringify(failed({ game: 'a', recording: '1' }, 'no'));
  const outcome = new Report([failure, passing('a', '1')]).done.get('a\n1');
  assert.deepEqual([outcome?.match, outcome?.problem], [false, 'no']);
});

test('a game passes only when all of its recordings have run and passed', () => {
  const cases = [
    { game: 'a', recording: '1' },
    { game: 'a', recording: '2' },
    { game: 'b', recording: '1' },
  ];
  const some = new Report([passing('a', '1'), passing('b', '1')]);
  assert.deepEqual(count(some.done, cases)[0], { test: 'match', games: 1, recordings: 2 });
  assert.equal(hasPassed(count(some.done, cases), cases), false);
  const all = new Report([passing('a', '1'), passing('a', '2'), passing('b', '1')]);
  assert.equal(hasPassed(count(all.done, cases), cases), true);
  const failure = JSON.stringify(failed({ game: 'a', recording: '1' }, 'no'));
  const most = new Report([failure, passing('a', '2'), passing('b', '1')]);
  assert.deepEqual(count(most.done, cases)[2], { test: 'touch', games: 1, recordings: 2 });
  assert.equal(hasPassed(count(new Map(), []), []), false);
});

class Memory implements Storage {
  #items = new Map<string, string>();
  get length() {
    return this.#items.size;
  }
  key = (at: number) => [...this.#items.keys()][at] ?? null;
  getItem = (key: string) => this.#items.get(key) ?? null;
  setItem = (key: string, value: string) => void this.#items.set(key, value);
  removeItem = (key: string) => void this.#items.delete(key);
  clear = () => this.#items.clear();
}

test('a run stops, goes on, and gives up what has ended the app twice', async () => {
  const tests = await testPack();
  const storage = new Memory();
  const first = header({ tests: tests.digest, build: '1', browser: 'x', fault: null });
  const played: string[] = [];
  const stopper = new AbortController();
  /** Stops in the recording named `at`, and crashes in the one named `dies`. */
  const go = (at: string, dies = '', signal = stopper.signal) =>
    run({
      tests,
      host: new Kept(storage),
      header: first,
      fault: null,
      stop: signal,
      play: (each) => {
        if (each.recording === dies) return Promise.reject(new Error('crash'));
        if (each.recording === at) {
          stopper.abort();
          return Promise.resolve(null);
        }
        played.push(each.recording);
        return Promise.resolve(JSON.parse(passing(each.game, each.recording)) as never);
      },
      changed: () => {},
      running: () => {},
    });
  await go('a_1');
  assert.deepEqual(played, ['a_0']);
  const on = new AbortController().signal;
  await assert.rejects(go('', 'a_1', on), /crash/);
  await assert.rejects(go('', 'a_1', on), /crash/);
  await go('', 'a_1', on);
  assert.deepEqual(played, ['a_0', 'b_0']);
  const host = new Kept(storage);
  const report = new Report(await host.open(first));
  assert.equal(report.done.size, 3);
  assert.equal(report.done.get('a\na_1')?.match, false);
  assert.match(host.text(), /^\{"format":2[^\n]*\n\{/);
  // A report of another build is started again.
  const other = header({ tests: tests.digest, build: '2', browser: 'x', fault: null });
  assert.deepEqual(await new Kept(storage).open(other), []);
});
