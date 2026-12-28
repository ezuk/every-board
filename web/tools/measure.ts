/**
 * Measures the built site and writes what it found as a table. Run it on a quiet machine.
 * Usage: npm run build && node tools/measure.ts [browser...] > ../docs/measurements/web.md
 * MINUTES says how long the computer plays against itself, 30 unless given.
 */
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { cpus, loadavg, release, totalmem } from 'node:os';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';
import { chromium, firefox, webkit, type Browser, type Page, type Worker } from '@playwright/test';

import { serve, SUBPATH } from './serve.ts';

const PORT = 4398;
const SLOW_PORT = 4399;
/** About what a phone has on a poor mobile network: 1.6 Mbit a second and 150 ms of delay. */
const SLOW_LINE = { delay: 150, bytesPerSecond: 200_000 };
const site = (port: number) => `http://127.0.0.1:${port}${SUBPATH}`;
const BOARDS = [
  'board/war/replacement/checkmate/chess/Chess',
  'board/space/line/Gomoku',
  'board/space/line/Connect6',
  'board/war/replacement/checkmate/shogi/Taikyoku Shogi',
  'dominoes/Block',
];
const DECISIONS = 30;
const GAMES = 100;
const MINUTES = Number(process.env['MINUTES'] ?? 30);
const SEED = 'ab'.repeat(32);

const dist = join(import.meta.dirname, '../dist');
const path = (id: string) => `#/game/${id.split('/').map(encodeURIComponent).join('/')}`;
const name = (id: string) => id.split('/').pop() ?? id;
const kb = (bytes: number) => `${Math.round(bytes / 1000)} kB`;
const mb = (bytes: number) => `${Math.round(bytes / 1e6)} MB`;
const ms = (value: number) => `${Math.round(value)} ms`;

/** The value that this share of all values does not exceed. */
function at(share: number, values: number[]): number {
  const sorted = values.toSorted((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.ceil(share * sorted.length) - 1)] ?? NaN;
}

const rows: string[][] = [];
const row = (browser: string, what: string, value: string, sample: string) =>
  rows.push([browser, what, value, sample]);

function sizes() {
  const files = readdirSync(dist, { recursive: true, encoding: 'utf8' }).filter((file) =>
    statSync(join(dist, file)).isFile(),
  );
  for (const [what, pattern] of [
    ['code (HTML, CSS, JavaScript)', /\.(js|css|html)$/],
    ['engine (WASM)', /\.wasm$/],
    ['games (pack.json)', /pack\.json$/],
    ['pictures and list of the library', /pictures|library\.json/],
  ] as const) {
    const found = files.filter((file) => pattern.test(file));
    const read = found.map((file) => readFileSync(join(dist, file)));
    const sum = (all: number[]) => all.reduce((a, b) => a + b, 0);
    const value = `${kb(sum(read.map((each) => each.length)))}, ${kb(sum(read.map((each) => gzipSync(each).length)))} gzipped`;
    row('-', `size: ${what}`, value, `${found.length} files`);
  }
}

/** Keeps the size of each answer of the engine, and how long it takes to read. */
const WATCH = `
  window.answers = [];
  const Real = Worker;
  window.Worker = class extends Real {
    set onmessage(listen) {
      super.onmessage = (event) => {
        if (event.data.is === 'answer') {
          const began = performance.now();
          JSON.parse(event.data.text);
          window.answers.push([event.data.text.length, performance.now() - began]);
        }
        listen(event);
      };
    }
  };
`;

async function open(browser: Browser) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
  await context.addInitScript(WATCH);
  // A busy machine takes minutes over what a quiet one does in a second.
  context.setDefaultTimeout(300_000);
  return context.newPage();
}

async function engine(page: Page): Promise<Worker> {
  const worker = page.workers()[0] ?? (await page.waitForEvent('worker'));
  return worker;
}

const memory = async (page: Page) =>
  (await engine(page)).evaluate(() => (self as unknown as { memoryBytes(): number }).memoryBytes());

/** A first visit with nothing cached, split into its parts. */
async function cold(browser: Browser, type: string, port: number, network: string) {
  const page = await open(browser);
  const began = Date.now();
  await page.goto(site(port));
  await page.locator('.thumbnail[data-painted]').first().waitFor({ timeout: 300_000 });
  const picture = Date.now() - began;
  await page.getByRole('button', { name: 'Try a game' }).click();
  await page
    .locator('.table [role=option]')
    .first()
    .waitFor({ state: 'attached', timeout: 300_000 });
  const playable = Date.now() - began;
  const parts = await (
    await engine(page)
  ).evaluate(() => {
    const fetched = performance.getEntriesByType('resource') as PerformanceResourceTiming[];
    const took = (end: string) => fetched.find(({ name }) => name.endsWith(end))?.duration ?? 0;
    const measured = (name: string) => performance.getEntriesByName(name)[0]?.duration ?? 0;
    return {
      wasm: took('.wasm'),
      pack: took('pack.json'),
      engine: measured('engine'),
      games: measured('games'),
    };
  });
  const sample = `1 visit, empty cache, ${network}`;
  row(type, 'first picture', ms(picture), sample);
  row(type, 'first playable board', ms(playable), sample);
  row(
    type,
    'of which network: engine, games (side by side)',
    `${ms(parts.wasm)}, ${ms(parts.pack)}`,
    sample,
  );
  row(type, 'of which compile and instantiate', ms(parts.engine - parts.wasm), sample);
  row(type, 'of which start the engine with all games', ms(parts.games), sample);
  await page.context().close();
}

/** The result of work that must not take longer than this. */
async function within<T>(limit: number, work: Promise<T>, failure: string): Promise<T> {
  let timer: NodeJS.Timeout | undefined;
  const late = new Promise<never>((_, fail) => {
    timer = setTimeout(() => fail(new Error(failure)), limit);
  });
  try {
    return await Promise.race([work, late]);
  } finally {
    clearTimeout(timer);
  }
}

/** Waits for a table that takes a move, and takes the device whenever it is passed on. */
async function ready(page: Page) {
  const pass = page.locator('.pass button.main:enabled');
  const idle = page.locator('.table:not([data-busy])');
  for (let tries = 0; tries < 10; tries++) {
    await idle.or(pass).first().waitFor();
    if (await idle.isVisible()) return;
    // The screen may be gone by now.
    await pass.click({ timeout: 30_000 }).catch(() => {});
  }
  throw new Error('The table did not come back after the device was passed on');
}

/** The menus that say who plays, once the game has been set up. */
async function seats(page: Page) {
  const who = page.getByRole('group', { name: 'Who plays' });
  await who.waitFor();
  const each = who.getByText('Choose for each player');
  if (await each.isVisible()) await each.click();
  return who.getByRole('combobox');
}

/** Plays at random and times each decision from the lifting of the finger to the next picture. */
async function decisions(page: Page, type: string, id: string) {
  await page.goto(`${site(PORT)}${path(id)}`);
  const play = page.getByRole('button', { name: 'Play', exact: true });
  await play.and(page.locator(':enabled')).waitFor();
  const menus = await seats(page);
  for (let at = 0; at < (await menus.count()); at++) await menus.nth(at).selectOption('human');
  const began = Date.now();
  await play.click();
  await page.locator('.table, .pass').waitFor();
  row(type, `${name(id)}: open a game`, ms(Date.now() - began), '1');

  const times: number[] = [];
  const paint: number[] = [];
  await page.evaluate(() => ((window as unknown as { answers: unknown[] }).answers.length = 0));
  let turn = 0;
  for (let step = 0; times.length < DECISIONS && step < 6 * DECISIONS; step++) {
    await ready(page);
    const again = page.getByRole('button', { name: 'Play again' });
    if (await again.isVisible()) await again.click();
    await ready(page);
    const open = page.locator('[role=option][data-use=open]');
    const choice = page.locator('.choices ul button');
    const spots = await open.count();
    const target = spots
      ? open.nth((turn * 7 + 3) % spots)
      : choice.nth((turn * 7 + 3) % Math.max(await choice.count(), 1));
    // A press outside the window would reach nothing.
    await target.scrollIntoViewIfNeeded();
    const box = await target.boundingBox();
    if (!box) break;
    const before = await page.locator('.table').getAttribute('data-decisions');
    const timed = page.evaluate(
      () =>
        new Promise<{ all: number; paint: number }>((done) => {
          let began = 0;
          let changed = false;
          addEventListener('pointerup', () => (began = performance.now()), {
            once: true,
            capture: true,
          });
          new MutationObserver((_, observer) => {
            if (changed) return;
            changed = true;
            observer.disconnect();
            const shown = performance.now();
            requestAnimationFrame(() =>
              setTimeout(() => {
                const now = performance.now();
                done({ all: now - began, paint: now - shown });
              }),
            );
          }).observe(document.body, {
            subtree: true,
            childList: true,
            attributeFilter: ['data-revision'],
          });
        }),
    );
    // The option lies over its place; a choice is a button.
    const at = spots
      ? { x: box.x, y: box.y }
      : { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    await page.mouse.click(at.x, at.y);
    const took = await within(60_000, timed, `${name(id)}: press ${step} changed nothing`);
    await page.locator('.table:not([data-busy]), .pass').first().waitFor();
    turn++;
    const after = await page
      .locator('.table')
      .getAttribute('data-decisions')
      .catch(() => null);
    if (after !== before) {
      times.push(took.all);
      paint.push(took.paint);
    }
  }
  const sample = `${times.length} decisions, warm`;
  row(
    type,
    `${name(id)}: decision to paint p50, p95`,
    `${ms(at(0.5, times))}, ${ms(at(0.95, times))}`,
    sample,
  );
  row(type, `${name(id)}: of which after the page changed p50`, ms(at(0.5, paint)), sample);
  const answers = await page.evaluate(
    () => (window as unknown as { answers: [number, number][] }).answers,
  );
  const size = answers.map(([length]) => length);
  const read = answers.map(([, took]) => took);
  row(
    type,
    `${name(id)}: answer to the page p50, largest`,
    `${kb(at(0.5, size))}, ${kb(Math.max(...size))}`,
    `${answers.length} answers`,
  );
  row(
    type,
    `${name(id)}: reading an answer p50, p95`,
    `${at(0.5, read).toFixed(1)} ms, ${at(0.95, read).toFixed(1)} ms`,
    `${answers.length} answers`,
  );
}

/** How many games the computer plays out in a second while it looks for a move. */
async function search(page: Page, type: string) {
  await page.goto(site(PORT));
  await page.getByRole('button', { name: 'Try a game' }).waitFor();
  for (const id of BOARDS.slice(0, 2)) {
    const found = await (
      await engine(page)
    ).evaluate(
      async ([id, seed]) => {
        const post = self.postMessage.bind(self);
        const ask = (command: object) =>
          new Promise<{ result: { session: number; playouts?: number } }>((done) => {
            self.postMessage = (message: { text: string }) =>
              done(JSON.parse(message.text) as never);
            const text = JSON.stringify({ v: 1, request: 0, ...command });
            self.onmessage?.(new MessageEvent('message', { data: { is: 'command', text } }));
          });
        const game = { pack: id };
        const opened = await ask({
          op: 'open',
          game,
          options: [],
          ruleset: null,
          seats: ['computer', 'computer'],
          seed,
        });
        const { session } = opened.result;
        let playouts = 0;
        const began = performance.now();
        while (performance.now() - began < 5000) {
          const thought = await ask({ op: 'think', session, seed, work: 200_000 });
          playouts = Math.max(playouts, thought.result.playouts ?? 0);
        }
        const perSecond = playouts / ((performance.now() - began) / 1000);
        await ask({ op: 'close', session });
        self.postMessage = post;
        return perSecond;
      },
      [id, SEED] as const,
    );
    row(type, `${name(id)}: search`, `${Math.round(found)} playouts a second`, '5 s');
  }
}

/** How long after a press the screen says that the work was stopped. */
async function cancel(page: Page, type: string) {
  const endless = readFileSync(join(import.meta.dirname, '../../fixtures/nasty/endless-turn.lud'));
  const times: number[] = [];
  for (let turn = 0; turn < 5; turn++) {
    await page.goto(site(PORT));
    await page
      .getByTestId('file')
      .setInputFiles({ name: `Endless ${turn}.lud`, mimeType: 'text/plain', buffer: endless });
    const stop = page.getByRole('button', { name: 'Stop' });
    await stop.waitFor();
    const timed = page.evaluate(
      () =>
        new Promise<number>((done) => {
          let began = 0;
          addEventListener('pointerup', () => (began = performance.now()), {
            once: true,
            capture: true,
          });
          new MutationObserver((_, observer) => {
            if (!document.querySelector('.problem')) return;
            observer.disconnect();
            requestAnimationFrame(() => setTimeout(() => done(performance.now() - began)));
          }).observe(document.body, { subtree: true, childList: true });
        }),
    );
    await stop.click();
    times.push(await within(60_000, timed, 'The stop was never shown'));
  }
  row(
    type,
    'Stop to the screen saying so, p50 and longest',
    `${ms(at(0.5, times))}, ${ms(Math.max(...times))}`,
    '5 stops of an endless file',
  );
}

async function manyGames(page: Page, type: string) {
  await page.goto(site(PORT));
  await page.locator('.cards a').first().waitFor();
  const ids = await page.evaluate(async (wanted) => {
    const script = document.querySelector('script[type=module]');
    const [code] = await Promise.all([
      fetch((script as HTMLScriptElement).src).then((r) => r.text()),
    ]);
    const [folder = ''] = /data-[0-9a-f]{12}\//.exec(code) ?? [];
    const { games } = (await (await fetch(folder + 'library.json')).json()) as {
      games: { id: string }[];
    };
    const step = Math.floor(games.length / wanted);
    return games
      .filter((_, at) => at % step === 0)
      .slice(0, wanted)
      .map(({ id }) => id);
  }, GAMES);
  const sizes: number[] = [];
  let failed = 0;
  for (const [number, id] of ids.entries()) {
    await page.goto(`${site(PORT)}${path(id)}`);
    const play = page.getByRole('button', { name: 'Play', exact: true });
    try {
      await play.and(page.locator(':enabled')).click();
      await page.locator('.table, .pass').waitFor();
    } catch {
      failed++;
    }
    if (number % 20 === 19) sizes.push(await memory(page));
  }
  row(
    type,
    'engine memory after each 20 of the games opened in a row',
    sizes.map(mb).join(', '),
    `${ids.length} games, ${failed} not started in 5 min`,
  );
}

async function longPlay(page: Page, type: string) {
  await page.goto(`${site(PORT)}${path('board/space/line/Gomoku')}`);
  await page
    .getByRole('button', { name: 'Play', exact: true })
    .and(page.locator(':enabled'))
    .waitFor();
  const menus = await seats(page);
  for (let at = 0; at < 2; at++) await menus.nth(at).selectOption('computer');
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  const sizes: number[] = [];
  let moves = 0;
  let games = 1;
  const end = Date.now() + MINUTES * 60_000;
  let next = Date.now();
  while (Date.now() < end) {
    await page.waitForTimeout(1000);
    const again = page.getByRole('button', { name: 'Play again' });
    if (await again.isVisible()) {
      moves += Number(await page.locator('.table').getAttribute('data-decisions'));
      games++;
      await again.click();
    }
    if (Date.now() >= next) {
      sizes.push(await memory(page));
      next += (MINUTES * 60_000) / 6;
    }
  }
  moves += Number(await page.locator('.table').getAttribute('data-decisions'));
  sizes.push(await memory(page));
  row(
    type,
    'computer against computer: engine memory over time',
    sizes.map(mb).join(', '),
    `${MINUTES} min, ${moves} moves, ${games} games`,
  );
}

const fast = serve(PORT);
const slow = serve(SLOW_PORT, { line: SLOW_LINE });
const load = loadavg();
sizes();
const wanted = process.argv.slice(2);
const versions: string[] = [];
for (const type of [chromium, firefox, webkit]) {
  if (wanted.length && !wanted.includes(type.name())) continue;
  const browser = await type.launch();
  versions.push(`${type.name()} ${browser.version()}`);
  console.error(type.name());
  await cold(browser, type.name(), PORT, 'same machine');
  await cold(browser, type.name(), SLOW_PORT, '1.6 Mbit/s, 150 ms');
  const page = await open(browser);
  for (const id of BOARDS) {
    console.error(name(id));
    await decisions(page, type.name(), id);
  }
  await search(page, type.name());
  await cancel(page, type.name());
  await manyGames(page, type.name());
  // Long, so in one browser only.
  if (type === chromium && MINUTES > 0) await longPlay(page, type.name());
  await browser.close();
}
fast.close();
slow.closeAllConnections();
slow.close();

const busy = (all: number[]) => all.map((each) => each.toFixed(1)).join(', ');
console.log(`# Measurements of the website

Written by \`web/tools/measure.ts\` on ${new Date().toISOString().slice(0, 10)}.

- Device: ${cpus()[0]?.model ?? 'unknown'}, ${cpus().length} cores, ${Math.round(totalmem() / 2 ** 30)} GB, ${process.platform} ${release()}
- Browsers: ${versions.join(', ')} (Playwright builds, without a window, not the installed ones)
- Load of the machine (1, 5, 15 min): ${busy(load)} at the start, ${busy(loadavg())} at the end. Above the number of cores, the times are too long.
- Not measured: any phone, Safari itself, and the memory of the page outside the engine.

| Browser | What | Value | Sample |
| --- | --- | --- | --- |
${rows.map((each) => `| ${each.join(' | ')} |`).join('\n')}`);
