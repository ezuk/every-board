/**
 * Runs the all-games test on the website: serves the test build, opens its page in a browser and
 * keeps the report. See `web/README.md`.
 *
 * Usage: node tools/games.ts [chromium|firefox|webkit] [--tests folder] [--report file]
 *          [--break digest|touch|drawing]
 * JOBS says how many pages share the recordings.
 */
import { once } from 'node:events';
import {
  appendFileSync,
  existsSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { readFile } from 'node:fs/promises';
import type { AddressInfo } from 'node:net';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';

import { chromium, firefox, webkit, type Browser, type BrowserContext } from '@playwright/test';

import { digest, openTests, type Named } from '../src/testing/pack.ts';
import {
  count,
  countLine,
  failures,
  FAULTS,
  hasPassed,
  keyOf,
  Report,
  started,
} from '../src/testing/report.ts';
import { serve, SUBPATH, TEST_PACK, TEST_ROOT } from './serve.ts';

const BROWSERS = { chromium, firefox, webkit };
/** A page that has said nothing for this long is taken to hang. */
const SILENCE = 10 * 60_000;
/** How often in a row a page may end without finishing a recording. */
const RESTARTS = 5;

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    tests: { type: 'string', default: TEST_PACK },
    report: { type: 'string' },
    break: { type: 'string' },
  },
});
const name = positionals[0] ?? 'chromium';
const fault = FAULTS.find((each) => each === values.break) ?? null;

function quit(message: string): never {
  console.error(message);
  process.exit(2);
}

if (!(name in BROWSERS)) quit(`Unknown browser "${name}": chromium, firefox or webkit`);
if (values.break && !fault) quit(`Unknown fault "${values.break}": ${FAULTS.join(', ')}`);
if (!existsSync(join(TEST_ROOT, 'test.html'))) {
  quit('There is no test build. See "The all-games test" in web/README.md.');
}
const browserName = name as keyof typeof BROWSERS;
const jobs = Math.max(1, Math.floor(Number(process.env.JOBS)) || 2);
const path = resolve(
  values.report ??
    join(TEST_ROOT, `../../target/apps/report-web-${name}${fault ? `-${fault}` : ''}.jsonl`),
);

// The same checks as the page makes, to count at the end.
const data = readdirSync(TEST_ROOT).find((each) => each.startsWith('data-')) ?? '';
const packed = readFileSync(join(TEST_ROOT, data, 'pack.json'));
const { games } = JSON.parse(packed.toString()) as { games: unknown[] };
const held = { digest: digest(packed), games: games.length };
const pack = await openTests((file) => readFile(join(values.tests, file)), held).catch(
  (error: unknown) => quit(error instanceof Error ? error.message : String(error)),
);

/** Holds the number of the process that writes the report. */
const lock = `${path}.lock`;

function isRunning(id: number): boolean {
  try {
    return process.kill(id, 0);
  } catch {
    return false;
  }
}

// Outcomes of another build would otherwise get into a report that has been started again.
if (existsSync(lock) && isRunning(Number(readFileSync(lock, 'utf8')))) {
  quit(`Another run is writing ${path}`);
}
writeFileSync(lock, String(process.pid));
process.on('exit', () => rmSync(lock, { force: true }));

/** The report on disk, and which page has which recording. */
let report = new Report();
let header = '';
const claims = new Map<string, { page: number; recording: Named }>();
let finished = 0;

function open(first: string): string[] {
  const { tests } = JSON.parse(first) as { tests: string };
  if (tests !== pack.digest || (header && first !== header)) {
    throw new Error('The pages do not test the same thing');
  }
  const before = existsSync(path) ? readFileSync(path, 'utf8') : '';
  if (before.split('\n', 1)[0] !== first) writeFileSync(path, `${first}\n`);
  else if (!before.endsWith('\n')) appendFileSync(path, '\n');
  const lines = readFileSync(path, 'utf8').split('\n').slice(1, -1);
  header = first;
  report = new Report(lines);
  return lines;
}

function claim(page: number, recording: Named): number | null {
  const key = keyOf(recording);
  if (report.done.has(key) || claims.has(key)) return null;
  claims.set(key, { page, recording });
  return report.starts.get(key) ?? 0;
}

const times = new Map<string, number>();

function append(line: string): void {
  appendFileSync(path, `${line}\n`);
  report.add(line);
  const added = new Report([line]);
  for (const [key, outcome] of added.done) {
    claims.delete(key);
    finished++;
    const seconds = ((Date.now() - (times.get(key) ?? Date.now())) / 1000).toFixed(1);
    const passed = outcome.match && outcome.display && outcome.touch;
    const all = `${report.done.size}/${pack.cases.length}`;
    console.log(
      `${all} ${passed ? 'passed' : 'FAILED'} ${outcome.game} ${outcome.recording} (${seconds} s)`,
    );
  }
  for (const key of added.starts.keys()) times.set(key, Date.now());
}

const server = serve(0, { root: TEST_ROOT, tests: values.tests });
await once(server, 'listening');
const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}${SUBPATH}test.html`;

let launched = BROWSERS[browserName].launch();

/** The browser, or a new one if it has died. All pages share it. */
async function living(): Promise<Browser> {
  const before = launched;
  const isAlive = (await before).isConnected();
  // Another page may have started one in the meantime.
  if (!isAlive && launched === before) launched = BROWSERS[browserName].launch();
  return launched;
}

/** One page until it has finished or ended. Says why the test cannot run, or nothing. */
async function sitting(number: number): Promise<string> {
  let context: BrowserContext | undefined;
  let watch: ReturnType<typeof setInterval> | undefined;
  try {
    context = await (await living()).newContext({ viewport: { width: 390, height: 844 } });
    const page = await context.newPage();
    let heard = Date.now();
    const done = new Promise<string>((end, lost) => {
      page.on('crash', () => lost(new Error('The page crashed')));
      page.on('close', () => lost(new Error('The page was closed')));
      watch = setInterval(() => {
        if (Date.now() - heard > SILENCE) lost(new Error('The page hangs'));
      }, 10_000);
      void page
        .exposeFunction('testOpen', (first: string) => open(first))
        .then(() => page.exposeFunction('testClaim', (of: Named) => claim(number, of)))
        .then(() => page.exposeFunction('testAppend', (line: string) => append(line)))
        .then(() => page.exposeFunction('testBeat', () => void (heard = Date.now())))
        .then(() => page.exposeFunction('testEnd', (refusal: string) => end(refusal)))
        .then(() =>
          page.addInitScript((broken) => {
            const on = window as unknown as Record<string, never>;
            Object.assign(window, {
              gamesTest: {
                open: on.testOpen,
                claim: on.testClaim,
                append: on.testAppend,
                beat: on.testBeat,
                end: on.testEnd,
                fault: broken,
              },
            });
          }, fault),
        )
        .then(() => page.goto(url))
        .catch(lost);
    });
    return await done;
  } catch (error) {
    console.error(`Page ${number + 1}: ${error instanceof Error ? error.message : String(error)}`);
    return 'ended';
  } finally {
    clearInterval(watch);
    await context?.close().catch(() => {});
    // What it had is free again. A start without an outcome stays in the report.
    for (const [key, { page }] of claims) if (page === number) claims.delete(key);
  }
}

async function worker(number: number): Promise<string> {
  for (let ended = 0; ended < RESTARTS;) {
    const before = finished;
    const result = await sitting(number);
    if (result !== 'ended') return result;
    ended = finished > before ? 1 : ended + 1;
  }
  return `Page ${number + 1} ended ${RESTARTS} times without finishing a recording.`;
}

for (const signal of ['SIGINT', 'SIGTERM'] as const) {
  process.once(signal, () => {
    // Ended from outside, which is not the fault of any recording.
    for (const { recording } of claims.values()) {
      appendFileSync(path, `${started(recording, false)}\n`);
    }
    process.exit(130);
  });
}

const began = Date.now();
const results = await Promise.all(Array.from({ length: jobs }, (_, number) => worker(number)));
await (await launched).close();
server.close();

const counts = count(report.done, pack.cases);
console.log(`\n${name}, ${((Date.now() - began) / 1000).toFixed(0)} s, report in ${path}`);
for (const each of counts) {
  console.log(countLine(each, pack.index.games, pack.cases.length));
}
for (const { game, recording, problem } of failures(report.done).slice(0, 10)) {
  console.log(`${game} ${recording}: ${problem}`);
}
for (const problem of new Set(results.filter(Boolean))) console.error(problem);
process.exit(hasPassed(counts, pack.cases) && !results.some(Boolean) ? 0 : 1);
