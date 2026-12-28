/** The page of the all-games test. Only a test build of the site has it. */
import { render } from 'preact';
import { useMemo } from 'preact/hooks';

import { startWorker, PACK } from '../app/services.ts';
import { settings } from '../app/settings.ts';
import { Store, useStore } from '../app/store.ts';
import { EngineError } from '../engine/client.ts';
import '../styles.css';
import { WatchedEngine } from './engine.ts';
import { Kept, type Driven, type Host } from './host.ts';
import { digest, openTests, type TestPack } from './pack.ts';
import { play } from './play.tsx';
import {
  count,
  countLine,
  failures,
  FAULTS,
  hasPassed,
  header,
  keyOf,
  Report,
  started,
} from './report.ts';
import { run } from './run.ts';
import './testing.css';

interface State {
  /** What the page is doing. */
  is: 'reading' | 'ready' | 'running' | 'stopping' | 'done' | 'refused';
  message: string;
  report: Report;
  recording: string;
  turn: string;
}

const state = new Store<State>({
  is: 'reading',
  message: '',
  report: new Report(),
  recording: '',
  turn: '',
});

declare global {
  interface Window {
    gamesTest?: Driven;
  }
}

const driven = window.gamesTest;
const asked = driven?.fault ?? new URLSearchParams(location.search).get('break');
const fault = FAULTS.find((each) => each === asked) ?? null;
const kept = driven ? null : new Kept(localStorage, fault ?? 'all');
const host: Host = driven
  ? {
      open: (first) => driven.open(first),
      claim: (recording) => driven.claim(recording),
      append: (line) => driven.append(line),
      beat: () => void driven.beat(),
    }
  : (kept as Kept);

const browser = () =>
  navigator.userAgent.includes('Firefox/')
    ? 'firefox'
    : navigator.userAgent.includes('Chrome/')
      ? 'chromium'
      : 'webkit';

async function bytes(url: URL | string): Promise<Uint8Array> {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${String(url)} could not be loaded (${response.status}).`);
  return new Uint8Array(await response.arrayBuffer());
}

const engine = new WatchedEngine(startWorker, PACK);

/** A player's build of the engine knows no digests. */
async function checkEngine(): Promise<void> {
  try {
    await engine.request('digest', { session: 0 });
  } catch (error) {
    if (error instanceof EngineError && error.failure.kind === 'missing') return;
    if (error instanceof EngineError) {
      throw new Error('This site was built without the test engine.', { cause: error });
    }
    throw error;
  }
}

async function prepare(): Promise<TestPack> {
  await checkEngine();
  const folder = new URL('tests/', document.baseURI);
  const { games } = await engine.send('hello', {});
  const pack = { digest: digest(await bytes(PACK)), games };
  return openTests((name) => bytes(new URL(name, folder)), pack);
}

let tests: TestPack | undefined;
let stopper = new AbortController();
/** The recording that is running, to take its start back if the page is left. */
let current: { game: string; recording: string } | null = null;

async function keepAwake(): Promise<void> {
  if (state.value.is !== 'running' || document.visibilityState !== 'visible') return;
  // Not every browser can, and it may refuse.
  await (navigator as Partial<Navigator>).wakeLock?.request('screen').catch(() => {});
}

async function go(holder: HTMLElement): Promise<void> {
  const pack = tests;
  if (!pack) return;
  stopper = new AbortController();
  if (kept) kept.running = true;
  state.change({ is: 'running', message: '' });
  void keepAwake();
  const stage = {
    engine,
    holder,
    stop: stopper.signal,
    turn: (number: number, of: number) => {
      state.change({ turn: `move ${number} of ${of}` });
      host.beat();
    },
  };
  await run({
    tests: pack,
    host,
    header: header({ tests: pack.digest, build: __BUILD__, browser: browser(), fault }),
    fault,
    stop: stopper.signal,
    play: (recording, broken) => play(recording, stage, broken),
    changed: (report) => state.change({ report }),
    running: (recording) => {
      current = recording && { game: recording.game, recording: recording.recording };
      state.change({ recording: current ? `${current.game} ${current.recording}` : '', turn: '' });
      host.beat();
    },
  });
  if (kept) kept.running = false;
  state.change({ is: stopper.signal.aborted ? 'ready' : 'done' });
}

function stop(): void {
  if (state.value.is !== 'running') return;
  if (kept) kept.running = false;
  state.change({ is: 'stopping' });
  stopper.abort();
  // The engine cannot listen while it works, so it is dropped.
  engine.stop();
}

function download(): void {
  if (!kept) return;
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([kept.text()], { type: 'application/jsonl' }));
  link.download = 'report-web.jsonl';
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
}

/** How long a page that is being left may take to let go of the report, in milliseconds. */
const LEAVING = 3000;

/** Takes the browser's report for this page until it is closed. Only one page may write to it. */
async function takeReport(): Promise<void> {
  if (driven || !('locks' in navigator)) return;
  await new Promise<void>((taken, refused) => {
    const untilClosed = () => {
      taken();
      return new Promise<never>(() => {});
    };
    navigator.locks
      .request('every-board-test', { signal: AbortSignal.timeout(LEAVING) }, untilClosed)
      .catch(() => refused(new Error('The test is open in another tab.')));
  });
}

const refuse = (error: unknown) => {
  const message = error instanceof Error ? error.message : String(error);
  state.change({ is: 'refused', message });
  return driven?.end(message);
};

/** What the report amounts to. It is only counted again when a recording has ended. */
function useCounts(report: Report) {
  return useMemo(() => {
    const cases = tests?.cases ?? [];
    const counts = count(report.done, cases);
    return {
      counts,
      done: cases.filter((each) => report.done.has(keyOf(each))).length,
      wrong: failures(report.done),
      passed: hasPassed(counts, cases),
      isWhole: counts.every(({ games }) => games === tests?.index.games),
    };
  }, [tests, report, report.done.size]);
}

function Panel({ start, again }: { start: () => void; again: () => void }) {
  const { is, message, report, recording, turn } = useStore(state);
  const cases = tests?.cases ?? [];
  const { counts, done, wrong, passed, isWhole } = useCounts(report);
  const end = isWhole
    ? 'Every game passed.'
    : 'Every recording passed, but not every game has run.';
  const words = {
    reading: 'Reading the test pack…',
    ready: 'Ready.',
    running: 'Testing. Keep this page in front.',
    stopping: 'Stopping…',
    done: `Finished. ${passed ? end : 'Not everything passed.'}`,
    refused: 'The test cannot run.',
  };
  return (
    <section class="test-panel">
      <h1>All-games test{fault && `, with a broken ${fault}`}</h1>
      <p role="status" data-state={is}>
        {words[is]} {message}
      </p>
      {tests && (
        <>
          <p>
            {done} of {cases.length} recordings have run.
            {recording && ` Now: ${recording}, ${turn}`}
          </p>
          <progress max={cases.length} value={done} />
          <pre class="test-counts">
            {counts
              .map((each) => countLine(each, tests?.index.games ?? 0, cases.length))
              .join('\n')}
          </pre>
        </>
      )}
      <div class="buttons">
        {is === 'ready' && (
          <button class="main" onClick={start}>
            {report.done.size || report.starts.size ? 'Go on' : 'Start'}
          </button>
        )}
        {kept && tests && <button onClick={download}>Download report</button>}
        {kept && (is === 'ready' || is === 'done') && <button onClick={again}>Start over</button>}
      </div>
      {wrong.length > 0 && (
        <>
          <h2>
            {wrong.length} failed{wrong.length > 10 && ', the first 10'}
          </h2>
          <ol>
            {wrong.slice(0, 10).map((each) => (
              <li key={keyOf(each)}>
                {each.game} {each.recording}: {each.problem}
              </li>
            ))}
          </ol>
        </>
      )}
    </section>
  );
}

/** The counts and the way to stop, over the head of the table, where nothing is touched. */
function Bar() {
  const { is, report } = useStore(state);
  const { counts, done } = useCounts(report);
  if (is !== 'running') return null;
  const passed = counts.map((each) => `${each.test} ${each.recordings}`);
  return (
    <div class="test-bar">
      {/* The panel says the same to screen readers, without speaking at every change. */}
      <span aria-hidden="true">
        {done}/{tests?.cases.length} · {passed.join(' · ')}
      </span>
      <button onClick={stop}>Stop</button>
    </div>
  );
}

export async function open(root: HTMLElement): Promise<void> {
  const holder = document.createElement('div');
  const around = document.createElement('div');
  root.append(holder, around);
  // As a player finds them, but without waiting for pieces to slide.
  settings.set({ ...settings.value, animation: false, coordinates: false });
  const start = () => void go(holder).catch(refuse);
  const again = () => {
    kept?.clear();
    state.change({ report: new Report(), is: 'ready' });
  };
  render(
    <>
      <Bar />
      <Panel start={start} again={again} />
    </>,
    around,
  );
  addEventListener('pagehide', () => {
    // The page ends the recording itself, so this is not a crash.
    if (kept && current) void kept.append(started(current, false));
    current = null;
  });
  addEventListener('visibilitychange', () => void keepAwake());
  try {
    await takeReport();
    tests = await prepare();
    const line = header({ tests: tests.digest, build: __BUILD__, browser: browser(), fault });
    if (kept) state.change({ report: new Report(await kept.open(line)) });
  } catch (error) {
    await refuse(error);
    return;
  }
  state.change({ is: 'ready' });
  if (driven) {
    await go(holder).then(() => driven.end(''), refuse);
  } else if (kept?.running) {
    start();
  }
}
