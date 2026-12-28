import { mkdir, readdir, readFile, writeFile } from 'node:fs/promises';
import { expect, test } from '@playwright/test';

import {
  ALWAYS_ENDS,
  FILLED,
  PLACING,
  WITH_OPTIONS,
  move,
  openFiles,
  path,
  start,
  status,
  table,
} from './app.ts';

test.beforeEach(async ({ page }) => {
  await page.goto('./');
  await expect(page.getByRole('button', { name: 'Try a game' })).toBeEnabled();
});

const play = (page: import('@playwright/test').Page) =>
  page.getByRole('button', { name: 'Play', exact: true });

test('a file with its definitions opens and plays, and its address says nothing', async ({
  page,
}) => {
  await openFiles(page, { 'Mine.lud': PLACING, 'Filled.def': FILLED });
  await expect(page.getByRole('heading', { name: 'Fill Up' })).toBeVisible();
  expect(new URL(page.url()).hash).toBe('#/file');
  await play(page).click();
  await expect(status(page)).toHaveText('Your move');
  expect(page.url()).toMatch(/#\/table\/[0-9a-f]{32}$/);
});

test('a file with a mistake shows where it is', async ({ page }) => {
  const bad =
    '(game "Bad" (players 2)\n  (equipment {(bored (square 3))})\n  (rules (play (move Add (to)))))';
  await openFiles(page, { 'Bad.lud': bad });
  const problem = page.getByRole('alert');
  await expect(problem).toContainText('There is a mistake in this file');
  await expect(problem).toContainText('Bad.lud, line 2');
  await expect(problem.locator('pre')).toHaveText('  (equipment {(bored (square 3))})');
  await expect(play(page)).toBeDisabled();
});

test('a game goes on after a file with a mistake was opened', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await move(page);
  const playing = page.url();
  await page.goto('./#/');
  await openFiles(page, { 'Bad.lud': '(game "Bad" (players 2)\n  (nonsense))' });
  await expect(page.getByRole('alert')).toContainText('While reading the rules');
  await page.goto(playing);
  await expect(status(page)).toHaveText('Player 2 to move');
  await expect(table(page)).not.toHaveAttribute('data-busy');
  await move(page);
  await expect(status(page)).toHaveText('Player 1 to move');
});

test('files made to be hard are opened or refused, and the site goes on', async ({ page }) => {
  const folder = new URL('../../fixtures/nasty/', import.meta.url);
  // The endless ones are left to the tests that stop the engine.
  const names = (await readdir(folder)).filter((name) => !name.startsWith('endless'));
  expect(names.length).toBeGreaterThan(5);
  for (const name of names) {
    await page.goto('./#/');
    await openFiles(page, { [name]: await readFile(new URL(name, folder), 'utf8') });
    await expect(
      page.getByRole('alert').or(play(page).and(page.locator(':enabled'))),
    ).toBeVisible();
    if (await play(page).isEnabled()) {
      await play(page).click();
      await expect(table(page).or(page.locator('.pass')).or(page.getByRole('alert'))).toBeVisible();
    }
  }
  await start(page, ALWAYS_ENDS);
  await move(page);
});

test('a missing definition can be added', async ({ page }) => {
  const mine = PLACING.replace('"Filled"', '"Mine"');
  await openFiles(page, { 'Mine.lud': mine });
  await expect(page.getByRole('alert')).toContainText('needs another file');
  await page.getByLabel('Add .def files').setInputFiles({
    name: 'Mine.def',
    mimeType: 'text/plain',
    buffer: Buffer.from(FILLED.replace('"Filled"', '"Mine"')),
  });
  await expect(play(page)).toBeEnabled();
});

test('a file that uses a rule left out of this version says which', async ({ page }) => {
  const filled = FILLED.replace('(is Full)', '(= (count Phases) 1)');
  await openFiles(page, { 'Mine.lud': PLACING, 'Filled.def': filled });
  const problem = page.getByRole('alert');
  await expect(problem).toContainText('This game cannot be played yet');
  await expect(problem).toContainText('This version does not support (count Phases)');
  await expect(problem).toContainText('Filled.def, line 1');
  await expect(play(page)).toBeDisabled();
});

test('a file that is no game is refused', async ({ page }) => {
  await openFiles(page, { 'notes.json': '{"hello": 1}' });
  await expect(page.getByRole('alert')).toContainText('not a game and not a saved game');
});

test('pasted text and dropped files open', async ({ page }) => {
  await page.getByRole('button', { name: 'Paste a game' }).click();
  await page
    .getByLabel('Text of the game')
    .fill(PLACING.replace('("Filled" (result Mover Win))', '(if (is Full) (result Mover Win))'));
  await page.getByRole('button', { name: 'Open', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Fill Up' })).toBeVisible();
  await page.getByRole('button', { name: 'Close' }).click();
  const transfer = await page.evaluateHandle(
    (text) => {
      const data = new DataTransfer();
      data.items.add(new File([text], 'Dropped.lud'));
      return data;
    },
    PLACING.replace('Fill Up', 'Dropped'),
  );
  await page.dispatchEvent('body', 'drop', { dataTransfer: transfer });
  await expect(page.locator('.page')).toBeVisible();
});

test('text can be selected past the edge of the sheet it is pasted into', async ({ page }) => {
  await page.setViewportSize({ width: 1000, height: 800 });
  await page.getByRole('button', { name: 'Paste a game' }).click();
  const text = page.getByLabel('Text of the game');
  await text.fill('(game "Mine"');
  const box = await text.boundingBox();
  if (!box) throw new Error('There is no text');
  await page.mouse.move(box.x + 80, box.y + 14);
  await page.mouse.down();
  await page.mouse.move(20, box.y + 14, { steps: 3 });
  await page.mouse.up();
  await expect(text).toHaveValue('(game "Mine"');
  await page.mouse.click(20, 20);
  await expect(page.locator('dialog')).toHaveCount(0);
});

test('opening one file after another takes one step back', async ({ page }) => {
  await openFiles(page, { 'One.lud': PLACING, 'Filled.def': FILLED });
  await expect(page.getByRole('heading', { name: 'Fill Up' })).toBeVisible();
  await openFiles(page, { 'Two.lud': PLACING.replace('Fill Up', 'Second'), 'Filled.def': FILLED });
  await expect(page.getByRole('heading', { name: 'Second' })).toBeVisible();
  await page.getByRole('button', { name: 'Close' }).click();
  await expect(page.locator('.page')).toHaveCount(0);
});

test('a link to a game that is not here says so', async ({ page }) => {
  await page.goto('./#/game/board/none/Nothing');
  await expect(page.getByRole('heading', { name: 'Unknown game' })).toBeVisible();
  await expect(page.getByRole('alert')).toContainText('This game is not here');
});

test('options and rulesets change the board before play', async ({ page }) => {
  await page.goto(`./${path(WITH_OPTIONS)}`);
  await expect(play(page)).toBeEnabled();
  const size = page.getByRole('combobox', { name: /Board Size/ });
  const shapes = () => page.locator('.preview svg path').count();
  const small = await shapes();
  await size.selectOption({ label: '4x4' });
  await expect.poll(shapes).toBeGreaterThan(small);
  await play(page).click();
  await expect(page.locator('[role=option]').first()).toBeAttached();
  await expect(table(page)).toBeVisible();
});

test('a game goes on after reload, is listed, exported, deleted and imported', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await move(page);
  await expect(status(page)).toHaveText('Player 2 to move');
  const label = await page.locator('.board').innerHTML();
  await page.reload();
  await expect(status(page)).toHaveText('Player 2 to move');
  await expect
    .poll(async () => (await page.locator('.board').innerHTML()).length)
    .toBeGreaterThan(label.length / 2);
  await expect(page.getByRole('button', { name: 'Undo' })).toBeEnabled();

  await page.getByRole('button', { name: 'More' }).click();
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Save as a file' }).click();
  const file = await download;
  expect(file.suggestedFilename()).toBe('Clobber.ludsave');
  const save = await readFile(await file.path(), 'utf8');
  // The file that the iPhone app's tests open.
  if (process.env['RECORD']) {
    await mkdir(SAVES, { recursive: true });
    await writeFile(new URL('website.ludsave', SAVES), save);
  }

  await page.getByRole('button', { name: 'Back to the library' }).click();
  await page
    .getByRole('region', { name: 'Continue' })
    .getByRole('link', { name: /Clobber/ })
    .click();
  await expect(status(page)).toHaveText('Player 2 to move');
  await page.getByRole('button', { name: 'More' }).click();
  await page.getByRole('button', { name: 'Delete' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
  await expect(page.getByRole('heading', { name: 'All games' })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Continue' })).toHaveCount(0);

  await openFiles(page, { 'Clobber.ludsave': save });
  await expect(status(page)).toHaveText('Player 2 to move');
  await page.reload();
  await expect(status(page)).toHaveText('Player 2 to move');
});

/** A saved game of each app, so that the other can show it opens it. */
const SAVES = new URL('../../fixtures/saves/', import.meta.url);

for (const [kind, name] of [
  ['the iPhone app', 'iphone.ludsave'],
  ['the website, before saved games had their own ending', 'website.ludsave'],
] as const) {
  test(`a saved game of ${kind} opens`, async ({ page }) => {
    const save = await readFile(new URL(name, SAVES), 'utf8');
    const { decisions } = JSON.parse(save) as { decisions: unknown[] };
    const old = name.startsWith('website') ? name.replace('.ludsave', '.save.json') : name;
    await openFiles(page, { [old]: save });
    await expect(table(page)).toHaveAttribute('data-decisions', String(decisions.length));
    await expect(page.getByRole('alert')).toHaveCount(0);
  });
}

test('a Worker that stops answering is replaced and the game restored', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await move(page);
  const [worker] = page.workers();
  if (!worker) throw new Error('There is no Worker');
  await worker.evaluate(() => {
    self.onmessage = () => {
      for (;;);
    };
  });
  await page.getByRole('button', { name: 'Undo' }).click();
  await page.getByRole('button', { name: 'Stop' }).click();
  await expect(page.getByText('Stopped. The game is as it was last saved.')).toBeVisible();
  await expect(status(page)).toHaveText('Player 2 to move');
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(status(page)).toHaveText('Player 1 to move');
});
