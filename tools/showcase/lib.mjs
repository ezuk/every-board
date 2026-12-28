/** What the showcase script does with the site. */
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export const HERE = import.meta.dirname;
export const ROOT = join(HERE, '../..');
export const OUT = join(ROOT, 'target/showcase/web');
export const SAVES = join(HERE, 'saves');
const PORT = Number(process.env.SHOWCASE_PORT ?? 4641);
export const BASE = `http://127.0.0.1:${PORT}/every/board/`;

const { chromium } = await import(join(ROOT, 'web/node_modules/playwright/index.mjs'));
mkdirSync(OUT, { recursive: true });
mkdirSync(SAVES, { recursive: true });

export async function serve() {
  const server = spawn('node', ['tools/serve.ts', String(PORT)], {
    cwd: join(ROOT, 'web'),
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  await new Promise((done, fail) => {
    server.stdout.once('data', done);
    server.once('exit', () => fail(new Error(`The server did not start on port ${PORT}`)));
  });
  return server;
}

export const launch = () => chromium.launch();

/** A page of its own, with its own storage, settings and repeatable chance. */
export async function open(browser, { width, height, scale, settings = {}, phone = false }) {
  const context = await browser.newContext({
    baseURL: BASE,
    viewport: { width, height },
    deviceScaleFactor: scale,
    isMobile: phone,
    hasTouch: phone,
    serviceWorkers: 'block',
  });
  const page = await context.newPage();
  await page.addInitScript((chosen) => {
    localStorage.setItem('every-board.settings', JSON.stringify(chosen));
    let state = 20261224;
    crypto.getRandomValues = (array) => {
      for (let at = 0; at < array.length; at++) {
        state = (state * 48271) % 2147483647;
        array[at] = state >> 7;
      }
      return array;
    };
  }, { appearance: 'light', hints: true, coordinates: false, animation: false, ...settings });
  // The website lets the computer's budget for one step grow without bound after steps that cost
  // nothing, and then "Thinking…" never ends. The script caps it on the way to the engine.
  await page.addInitScript(() => {
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (message, ...rest) {
      const text = message?.text?.replace(
        /"work":(\d+)/,
        (_, work) => `"work":${Math.min(work, 300000)}`,
      );
      return post.call(this, text ? { ...message, text } : message, ...rest);
    };
  });
  page.setDefaultTimeout(90_000);
  return page;
}

export const gamePath = (id) => `./#/game/${id.split('/').map(encodeURIComponent).join('/')}`;
const table = (page) => page.locator('.table');
export const revision = (page) =>
  page.evaluate(() => Number(document.querySelector('.table')?.dataset.revision));
export const decisions = (page) =>
  page.evaluate(() => Number(document.querySelector('.table')?.dataset.decisions));
export const over = (page) => page.getByRole('button', { name: 'Play again' }).isVisible();
export const ready = (page) =>
  page.waitForFunction(() => !document.querySelector('.table[data-busy]'));

export async function seat(page, seats) {
  const who = page.getByRole('group', { name: 'Who plays' });
  const each = who.getByText('Choose for each player');
  if (await each.isVisible()) await each.click();
  const menus = who.getByRole('combobox');
  const count = await menus.count();
  for (let at = 0; at < count; at++) await menus.nth(at).selectOption(seats[at] ?? seats.at(-1));
}

/** Opens the page of a game and waits until the game has been set up. */
export async function gamePage(page, id, options = []) {
  await page.goto(gamePath(id));
  const play = page.getByRole('button', { name: 'Play', exact: true });
  await play.and(page.locator(':enabled')).waitFor();
  for (const [heading, label] of options) {
    await page.getByRole('combobox', { name: heading }).selectOption({ label });
    await page.waitForTimeout(400);
    await play.and(page.locator(':enabled')).waitFor();
  }
}

export async function start(page, id, seats, options) {
  await gamePage(page, id, options);
  await seat(page, seats);
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  await page.locator('.table, .pass').first().waitFor();
}

async function newer(page, before) {
  await page.waitForFunction(
    (before) => {
      const shown = document.querySelector('.table');
      return !shown || (Number(shown.dataset.revision) > before && !shown.dataset.busy);
    },
    before,
  );
}

/** Touches the usable place whose name matches, as a finger would. */
export async function touch(page, name) {
  const spots = page.locator('[role=option]:not([data-use=none])').filter({ hasText: name });
  try {
    await spots.first().waitFor({ state: 'attached', timeout: 15_000 });
  } catch {
    const all = await page.locator('[role=option]').allTextContents();
    const chosen = await page.locator('.choices button').allTextContents();
    const status = await page.locator('.status').textContent();
    throw new Error(`no place ${name}; ${status}; choices ${chosen}; places ${all.join(' | ')}`);
  }
  await page.evaluate(
    () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))),
  );
  const box = await spots.first().boundingBox();
  const before = await revision(page);
  await page.mouse.click(box.x, box.y);
  await newer(page, before);
}

export async function choose(page, label) {
  const before = await revision(page);
  await page.locator('.choices button').filter({ hasText: label }).first().click();
  await newer(page, before);
}

export const square = (name) => new RegExp(`\\b${name}\\b`);

/**
 * Plays a list of moves. "E2-E4" picks and puts, "E4" touches once, "!Pass" takes a named choice
 * and "*kakugyo@E5" drops from the hand.
 */
export async function moves(page, list) {
  for (const move of list.trim().split(/\s+/)) {
    try {
      if (move.startsWith('!')) await choose(page, move.slice(1).replaceAll('_', ' '));
      else if (move.startsWith('*')) {
        const [piece, to] = move.slice(1).split('@');
        await touch(page, new RegExp(`^Hand.*${piece}`));
        await touch(page, square(to));
      } else for (const at of move.split('-')) await touch(page, square(at));
    } catch (error) {
      throw new Error(`at ${move}: ${error.message}`);
    }
  }
}

/** Lets the computer play until so many decisions, the end of the game or the time is up. */
export async function computer(page, count, whole = 240_000) {
  const waited = page.waitForFunction(
    (count) =>
      Number(document.querySelector('.table')?.dataset.decisions) >= count ||
      [...document.querySelectorAll('button')].some((b) => b.textContent === 'Play again'),
    count,
    { timeout: whole, polling: 100 },
  );
  await waited.catch(async () => console.log('  stopped at', await decisions(page)));
  const pause = page.getByRole('button', { name: 'Pause' });
  if (await pause.isVisible()) await pause.click().catch(() => {});
  await ready(page);
}

export const saveFile = (key) => join(SAVES, `${key}.json`);

/** Keeps the game, with people in every seat so that nothing moves when it is opened again. */
export async function keep(page, key, seats) {
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'More' }).click();
  await page.getByRole('button', { name: 'Save as a file' }).click();
  const save = JSON.parse(readFileSync(await (await download).path(), 'utf8'));
  save.seats = seats ?? save.seats.map(() => 'computer');
  writeFileSync(saveFile(key), `${JSON.stringify(save)}\n`);
}

/** Set SHOWCASE_ANEW=1 to play the games again and write over the saves. */
export const kept = (key) => !process.env.SHOWCASE_ANEW && existsSync(saveFile(key));

export async function openFile(page, path) {
  await page.goto('./');
  await page.getByTestId('file').setInputFiles(path);
}

export async function restore(page, key) {
  // With the computer in every seat, stop it the moment the table offers to.
  await page.addInitScript(() => {
    new MutationObserver(() => {
      for (const button of document.querySelectorAll('.table .choices button'))
        if (button.textContent === 'Pause') button.click();
    }).observe(document, { childList: true, subtree: true });
  });
  await openFile(page, saveFile(key));
  await page.locator('.table, .pass').first().waitFor();
  await ready(page);
}

/** The board with its hands and dice, without the names and buttons around it. */
export async function cut(page, file, pad = 4) {
  const clip = await page.evaluate((pad) => {
    scrollTo(0, 0);
    document.activeElement?.blur();
    const parts = document.querySelectorAll('.table .ground, .table [data-piece]');
    const boxes = [...parts].map((each) => each.getBoundingClientRect()).filter((b) => b.width);
    const x = Math.max(0, Math.min(...boxes.map((b) => b.left)) - pad);
    const y = Math.max(0, Math.min(...boxes.map((b) => b.top)) - pad);
    return {
      x,
      y,
      width: Math.min(innerWidth, Math.max(...boxes.map((b) => b.right)) + pad) - x,
      height: Math.max(...boxes.map((b) => b.bottom)) + pad - y,
    };
  }, pad);
  await page.screenshot({ path: join(OUT, `${file}.png`), clip });
}

/** Makes the window just high enough for the board, which keeps the hands next to it. */
export async function fit(page, width) {
  for (let turn = 0; turn < 3; turn++) {
    const spare = await page.evaluate(() => {
      const holder = document.querySelector('.table .board').getBoundingClientRect();
      const ground = document.querySelector('.board .ground').getBoundingClientRect();
      return holder.height - ground.height - 24;
    });
    const { height } = page.viewportSize();
    // Higher than wide, so that hands stay above and below the board.
    const next = Math.round(Math.max(width + 2, height - spare));
    if (Math.abs(next - height) < 3) break;
    await page.setViewportSize({ width, height: next });
    await page.waitForTimeout(250);
  }
}
