/** What the player does while the engine is at work, and what happens when the engine fails. */
import { readFile } from 'node:fs/promises';
import { expect, test, type Page, type Worker } from '@playwright/test';

import { ALWAYS_ENDS, FILLED, PLACING, move, openFiles, start, status, table } from './app.ts';

const play = (page: Page) => page.getByRole('button', { name: 'Play', exact: true });
const thinking = (page: Page) => page.getByText('Thinking…');

/** The Worker of the page, once it listens. */
async function engine(page: Page): Promise<Worker> {
  await expect.poll(() => page.workers().length).toBe(1);
  const [worker] = page.workers();
  if (!worker) throw new Error('There is no Worker');
  await expect.poll(() => worker.evaluate(() => typeof self.onmessage)).toBe('function');
  return worker;
}

/** A game file that the engine never finishes setting up. */
const endless = () =>
  readFile(new URL('../../fixtures/nasty/endless-turn.lud', import.meta.url), 'utf8');

test('restarting while the computer thinks', async ({ page }) => {
  await start(page, ALWAYS_ENDS, ['human', 'computer']);
  await move(page);
  await expect(thinking(page)).toBeVisible();
  await page.getByRole('button', { name: 'More' }).click();
  await page.getByRole('button', { name: 'Restart' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Restart' }).click();
  await expect(table(page)).toHaveAttribute('data-decisions', '0');
  // Nothing of the game before arrives late.
  await page.waitForTimeout(2000);
  await expect(table(page)).toHaveAttribute('data-decisions', '0');
  await expect(status(page)).toHaveText('Your move');
  await move(page);
  await expect(table(page)).toHaveAttribute('data-decisions', '2');
});

test('another file is opened while one is still loading', async ({ page }) => {
  await page.goto('./');
  const worker = await engine(page);
  // As a slow phone would, the engine takes its time over every command.
  await worker.evaluate(() => {
    const answer = self.onmessage as (event: MessageEvent) => void;
    self.onmessage = (event) => setTimeout(() => answer.call(self, event), 700);
  });
  await openFiles(page, { 'One.lud': PLACING, 'Filled.def': FILLED });
  await expect(page.locator('.page')).toBeVisible();
  await openFiles(page, { 'Two.lud': PLACING.replace('Fill Up', 'Second'), 'Filled.def': FILLED });
  await expect(page.getByRole('heading', { name: 'Second' })).toBeVisible();
  await expect(play(page)).toBeEnabled();
  await play(page).click();
  await expect(page.getByRole('heading', { name: 'Second', level: 1 })).toBeVisible();
  await expect(page.getByRole('alert')).toHaveCount(0);
});

test('a file that never loads is stopped, and the one opened after it is shown', async ({
  page,
}) => {
  await page.goto('./');
  await openFiles(page, { 'Endless.lud': await endless() });
  // The engine is at it, and will not come to an end.
  const stop = page.getByRole('button', { name: 'Stop' });
  await expect(stop).toBeVisible();
  await openFiles(page, { 'Two.lud': PLACING, 'Filled.def': FILLED });
  await stop.click();
  await expect(page.getByRole('heading', { name: 'Fill Up' })).toBeVisible();
  await expect(play(page)).toBeEnabled();
  await expect(page.getByRole('alert')).toHaveCount(0);
});

test('the loading of an endless file is stopped by the player', async ({ page }) => {
  await page.goto('./');
  await openFiles(page, { 'Endless.lud': await endless() });
  await page.getByRole('button', { name: 'Stop' }).click();
  await expect(page.getByRole('alert')).toContainText('was stopped');
  await start(page, ALWAYS_ENDS);
  await move(page);
  await expect(status(page)).toHaveText('Player 2 to move');
});

/** Hides or shows the page, with the events that a phone sends. */
const show = (page: Page, visible: boolean) =>
  page.evaluate(
    (state) => {
      Object.defineProperty(document, 'visibilityState', { configurable: true, value: state });
      document.dispatchEvent(new Event('visibilitychange'));
      dispatchEvent(new PageTransitionEvent(state === 'hidden' ? 'pagehide' : 'pageshow'));
    },
    visible ? 'visible' : 'hidden',
  );

test('the page is left in the middle of a search and comes back', async ({
  page,
  context,
  browserName,
}) => {
  await start(page, ALWAYS_ENDS, ['human', 'computer']);
  await move(page);
  await expect(thinking(page)).toBeVisible();
  // Only Chromium can freeze a page, as a phone does with one in the background.
  const devtools = browserName === 'chromium' ? await context.newCDPSession(page) : null;
  await show(page, false);
  await devtools?.send('Page.setWebLifecycleState', { state: 'frozen' });
  await new Promise((done) => setTimeout(done, 3000));
  await devtools?.send('Page.setWebLifecycleState', { state: 'active' });
  await show(page, true);
  await expect(status(page)).toHaveText('Your move');
  await expect(table(page)).toHaveAttribute('data-decisions', '2');
  await expect(page.getByText('Something went wrong')).toHaveCount(0);
  await move(page);
});

/** Sends a command to the engine behind the back of the page, and returns the answers. */
const ask = (worker: Worker, commands: object[]) =>
  worker.evaluate((commands) => {
    const post = self.postMessage.bind(self);
    const answers: string[] = [];
    self.postMessage = (message: { text?: string }) => answers.push(message.text ?? '');
    for (const command of commands) {
      const text = JSON.stringify({ v: 1, request: 0, ...command });
      self.onmessage?.(new MessageEvent('message', { data: { is: 'command', text } }));
    }
    self.postMessage = post;
    return answers;
  }, commands);

test.describe('an engine that can be told to fail', () => {
  // A service worker would serve the engine of the build.
  test.use({ serviceWorkers: 'block' });

  test('a trap inside the engine is survived, and the game restored', async ({ page }) => {
    const wasm = new URL('../../target/apps/web-testing/ludii_bg.wasm', import.meta.url);
    await page
      .context()
      .route('**/*.wasm', async (route) =>
        route.fulfill({ body: await readFile(wasm), contentType: 'application/wasm' }),
      );
    await start(page, ALWAYS_ENDS);
    await move(page);
    const worker = await engine(page);
    const [answer] = await ask(worker, [{ op: 'panic', later: true }]);
    expect(answer).toContain('"ok":true');
    await page.getByRole('button', { name: 'Undo' }).click();
    await expect(page.getByText('Something went wrong inside the engine')).toBeVisible();
    await expect(status(page)).toHaveText('Player 2 to move');
    await expect(table(page)).toHaveAttribute('data-decisions', '1');
    await move(page);
    await expect(table(page)).toHaveAttribute('data-decisions', '2');
  });
});

test('fifty games opened and left leave no session behind', async ({ page }) => {
  test.slow();
  const games = [
    ALWAYS_ENDS,
    'board/war/replacement/checkmate/chess/Chess',
    'board/space/line/Tic-Tac-Toe',
    'board/space/connection/Hex',
    'board/sow/two_rows/Oware',
  ];
  await page.goto('./');
  const worker = await engine(page);
  for (let turn = 0; turn < 50; turn++) {
    await start(page, games[turn % games.length] ?? ALWAYS_ENDS);
    await page.getByRole('button', { name: 'Back to the library' }).click();
    await expect(page.locator('.table')).toHaveCount(0);
  }
  // The same engine has done it all, and it gave out at least two numbers a game.
  expect(page.workers()).toEqual([worker]);
  const views = Array.from({ length: 150 }, (_, at) => ({ op: 'view', session: at + 1 }));
  await expect
    .poll(async () => (await ask(worker, views)).filter((a) => !a.includes('"missing"')))
    .toEqual([]);
});
