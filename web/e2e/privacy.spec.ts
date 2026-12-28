/** Files from anywhere do no harm, and nothing of a player's own goes anywhere. */
import { readFile } from 'node:fs/promises';
import { expect, test, type Page } from '@playwright/test';

import {
  ALWAYS_ENDS,
  FILLED,
  PLACING,
  begin,
  move,
  openFiles,
  start,
  status,
  table,
} from './app.ts';

const play = (page: Page) => page.getByRole('button', { name: 'Play', exact: true });

test.beforeEach(async ({ page }) => {
  await page.goto('./');
  await expect(page.getByRole('button', { name: 'Try a game' })).toBeEnabled();
});

test('markup and script in a game file are only text', async ({ page }) => {
  const complaints: string[] = [];
  const asked: string[] = [];
  page.on('dialog', (dialog) => complaints.push(dialog.message()));
  page.on('pageerror', (error) => complaints.push(error.message));
  page.on('console', (message) => message.type() === 'error' && complaints.push(message.text()));
  page.on('request', (request) => asked.push(request.url()));
  const file = new URL('../../fixtures/nasty/hostile.lud', import.meta.url);
  await openFiles(page, { 'hostile.lud': await readFile(file, 'utf8') });
  const sheet = page.locator('.page');
  await expect(sheet.getByRole('heading', { level: 2 })).toHaveText(/<img src=x onerror=/);
  await expect(play(page)).toBeEnabled();
  // Nothing of it became an element, and no address other than on the web became a link.
  await expect(sheet.locator('script, iframe, img, b')).toHaveCount(0);
  await expect(sheet.locator('a')).toHaveCount(0);
  await play(page).click();
  await expect(table(page)).toBeVisible();
  await move(page);
  await expect(table(page).locator('script, img, b')).toHaveCount(0);
  expect(complaints).toEqual([]);
  expect(asked.filter((url) => /example\.org|\/x$|Filled/.test(url))).toEqual([]);
});

/** Words that nothing but the player's own file holds. */
const MARK = 'Zyzzyva';
const MINE = PLACING.replace('Fill Up', `${MARK} Game`).replace('Fill the board.', `${MARK} text.`);

/** Everything that the browser keeps for the site, as text. */
const kept = (page: Page) =>
  page.evaluate(async () => {
    const found = [localStorage, sessionStorage].flatMap((store) =>
      Object.keys(store).map((key) => String(store.getItem(key))),
    );
    for (const name of await caches.keys()) {
      const cache = await caches.open(name);
      for (const request of await cache.keys()) {
        const response = await cache.match(request);
        found.push(request.url, (await response?.text()) ?? '');
      }
    }
    for (const { name = '' } of await indexedDB.databases()) {
      const database = await new Promise<IDBDatabase>((done) => {
        const request = indexedDB.open(name);
        request.onsuccess = () => done(request.result);
      });
      for (const table of database.objectStoreNames) {
        const all = database.transaction(table).objectStore(table).getAll();
        await new Promise((done) => (all.onsuccess = done));
        found.push(JSON.stringify(all.result));
      }
      database.close();
    }
    return found.join('\n');
  });

test('a file that is only looked at is not kept', async ({ page }) => {
  await page.evaluate(() => navigator.serviceWorker.ready);
  await openFiles(page, { [`${MARK}.lud`]: MINE, 'Filled.def': FILLED });
  await expect(play(page)).toBeEnabled();
  expect(await kept(page)).not.toContain(MARK);
  // Playing it is the clear action that keeps it, so the search above would have found it.
  await play(page).click();
  await expect(table(page)).toBeVisible();
  await move(page);
  await expect.poll(() => kept(page)).toContain(MARK);
});

test('no request says anything about a game of the player', async ({ page, context }) => {
  const sent: string[] = [];
  context.on('request', (request) => {
    const body = request.postData() ?? '';
    const headers = Object.values(request.headers()).join(' ');
    sent.push(decodeURIComponent(`${request.url()} ${headers} ${body}`));
  });
  await openFiles(page, { [`${MARK}.lud`]: MINE, 'Filled.def': FILLED });
  await begin(page, ['human', 'human']);
  await move(page);
  // The move is being stored.
  await expect(table(page)).not.toHaveAttribute('data-busy');
  const made = (await table(page).getAttribute('data-decisions')) ?? '';
  await page.reload();
  await expect(table(page)).toHaveAttribute('data-decisions', made);
  await page.getByRole('button', { name: 'More' }).click();
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Save as a file' }).click();
  expect((await download).suggestedFilename()).toBe(`${MARK} Game.ludsave`);
  expect(sent.length).toBeGreaterThan(3);
  expect(sent.filter((request) => request.includes(MARK))).toEqual([]);
});

/** The saved game in the browser's storage, as it is. */
const record = (page: Page, change?: number) =>
  page.evaluate(async (change) => {
    const [{ name = '' } = {}] = await indexedDB.databases();
    const database = await new Promise<IDBDatabase>((done) => {
      const request = indexedDB.open(name);
      request.onsuccess = () => done(request.result);
    });
    const [table = ''] = database.objectStoreNames;
    const store = database.transaction(table, 'readwrite').objectStore(table);
    const all = store.getAll();
    await new Promise((done) => (all.onsuccess = done));
    const [game] = all.result as { save: { version: number } }[];
    if (game && change !== undefined) {
      game.save.version = change;
      await new Promise((done) => (store.put(game).onsuccess = done));
    }
    database.close();
    return JSON.stringify(game);
  }, change);

test('a saved game of another version is refused and left as it was', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await move(page);
  await expect(table(page)).not.toHaveAttribute('data-busy');
  const address = page.url();
  await page.goto('./#/');
  await expect(page.locator('.table')).toHaveCount(0);
  const before = await record(page, 999);
  expect(before).toContain('"version":999');
  await page.goto(address);
  await page.reload();
  await expect(page.getByRole('alert')).toContainText('format 999, which cannot be read');
  expect(await record(page)).toBe(before);
});

/** A game whose rule for placing a piece is wrapped in this many brackets. */
const nested = (times: number) =>
  MINE.replace(
    '(to (sites Empty))',
    `(to (sites Empty) if:${'(not '.repeat(times)}False${')'.repeat(times)})`,
  );

test('the deepest description that is allowed plays, and one level more is refused', async ({
  page,
}) => {
  // Brackets may be nested 200 deep, and the game itself takes five of them.
  await openFiles(page, { 'Deep.lud': nested(195), 'Filled.def': FILLED });
  await play(page).click();
  await expect(table(page)).toBeVisible();
  await move(page);
  await expect(status(page)).toHaveText('Player 2 to move');
  await page.goto('./#/');
  await openFiles(page, { 'Deeper.lud': nested(196), 'Filled.def': FILLED });
  await expect(page.getByRole('alert')).toContainText('nested more than 200 deep');
});
