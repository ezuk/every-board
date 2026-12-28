/** Strange games: huge, long and narrow, with hands, dice, secrets, many players and choices. */
import { expect, test, type Locator, type Page } from '@playwright/test';

import { middle, numbers, path, revision, start, table } from './app.ts';

/** Where to put a screenshot of every game, to be looked at. */
const SHOTS = process.env['SHOTS'];

const GAMES = [
  'dominoes/Block',
  'board/war/replacement/checkmate/shogi/Taikyoku Shogi',
  'board/race/escape/Pagade Kayi Ata (Sixteen-handed)',
  'board/race/escape/Nama',
  'board/race/reach/Shing Quon Tu',
  'board/war/replacement/eliminate/all/Chukaray',
  'board/race/escape/20 Squares',
  'board/war/replacement/checkmate/chess/Acedrex de los Cuatros Tiempos',
  'board/war/replacement/eliminate/target/L&apos;attaque',
  'board/sow/two_rows/En Gehe',
  'puzzle/planning/2048',
  'puzzle/planning/Maze',
  'puzzle/deduction/Sudoku',
  'puzzle/deduction/Slitherlink',
  'board/space/territory/Pyrga',
  'board/space/line/Bravalath',
  'math/So Long Sucker',
  'board/war/replacement/checkmate/xiangqi/Qi Guo Xiangxi',
  // The six games that the core was proved on.
  'board/space/line/Tic-Tac-Toe',
  'board/space/connection/Hex',
  'board/war/leaping/diagonal/English Draughts',
  'board/war/replacement/checkmate/chess/Chess',
  'board/sow/two_rows/Oware',
  'board/race/escape/Backgammon',
].map((id) => id.replace('&apos;', "'"));

/** Takes the device if it is asked for. */
async function take(page: Page) {
  const pass = page.locator('.pass button.main:not([aria-disabled=true])');
  if (await page.locator('.pass').count()) await pass.waitFor();
  if (await pass.isVisible()) await pass.click();
  await expect(table(page)).toBeVisible();
}

/**
 * Makes one decision by name, or by a click where the place is on the screen. A touch that misses
 * changes the position's number without making a move or picking anything, and fails here.
 */
async function decide(page: Page) {
  const decisions = () => table(page).getAttribute('data-decisions').then(Number);
  const picked = page.locator('[role=option][aria-selected=true]');
  await expect(table(page)).not.toHaveAttribute('data-busy');
  const before = { revision: await revision(page), decisions: await decisions() };
  let touched = 'a choice by name';
  const open = page.locator('[role=option][data-use=open]');
  const choice = page.locator('.choices ul button');
  if (await open.count()) {
    const spot = open.first();
    // As the keyboard does, this keeps clear of the buttons that stay at the bottom.
    await spot.evaluate((element) => element.scrollIntoView({ block: 'nearest' }));
    const { x, y } = await middle(spot);
    touched = await page.evaluate(
      ([x, y]) => `${x},${y} on ${document.elementFromPoint(x, y)?.outerHTML.slice(0, 120)}`,
      [x, y] as const,
    );
    await page.mouse.click(x, y);
  } else if (await choice.count()) {
    await choice.first().click();
  } else return false;
  const passed = () => page.locator('.pass').count();
  await expect
    .poll(async () => (await passed()) > 0 || (await revision(page)) > before.revision, touched)
    .toBe(true);
  if (!(await passed())) {
    await expect(table(page)).not.toHaveAttribute('data-busy');
    expect((await decisions()) > before.decisions || (await picked.count()) > 0).toBe(true);
  }
  await take(page);
  return true;
}

for (const [device, viewport] of [
  ['phone', { width: 375, height: 667 }],
  ['lying phone', { width: 667, height: 375 }],
  ['desk', { width: 1280, height: 720 }],
  ['tall phone', { width: 390, height: 844 }],
  ['tablet', { width: 768, height: 1024 }],
] as const) {
  for (const id of GAMES) {
    const name = id.split('/').pop() ?? id;
    test(`${name} can be played on a ${device}`, async ({ page }) => {
      const errors: string[] = [];
      page.on('pageerror', (error) => errors.push(error.message));
      await page.setViewportSize(viewport);
      await start(page, id);
      await take(page);
      let made = 0;
      while (made < 6 && (await decide(page))) made++;
      expect(made).toBeGreaterThan(0);
      const wide = await page.evaluate(() => document.documentElement.scrollWidth);
      expect(wide).toBeLessThanOrEqual(viewport.width);
      // The board keeps a usable size.
      const board = await page.locator('.board').boundingBox();
      expect(board?.width).toBeGreaterThan(viewport.width / 3);
      expect(board?.height).toBeGreaterThan(200);
      expect(errors).toEqual([]);
      if (SHOTS) await page.screenshot({ path: `${SHOTS}/${device}-${name}.png` });
    });
  }
}

test('a piece lands on the place that was touched, however the board grows', async ({ page }) => {
  await start(page, 'board/space/line/Bravalath');
  const pick = numbers(3);
  const open = page.locator('[role=option][data-use=open]');
  for (let turn = 1; turn <= 5; turn++) {
    const before = await open.allTextContents();
    const at = pick(before.length);
    const { x, y } = await middle(open.nth(at));
    await page.mouse.click(x, y);
    await expect(table(page)).toHaveAttribute('data-decisions', String(turn));
    await expect(table(page)).not.toHaveAttribute('data-busy');
    const after = await open.allTextContents();
    expect(before.filter((place) => !after.includes(place))).toEqual([before[at]]);
  }
});

test('a finger between small places means the nearest one', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 667 });
  await start(page, 'board/space/territory/Go');
  const open = page.locator('[role=option][data-use=open]');
  const before = await open.allTextContents();
  const at = (name: string) => before.findIndex((label) => label.startsWith(name));
  const [here, right] = [at('J10'), at('K10')];
  const { x, y } = await middle(open.nth(here));
  // Nearly halfway to the next place on a slant, which is outside the place itself.
  const apart = (await middle(open.nth(right))).x - x;
  await page.mouse.click(x + 0.45 * apart, y + 0.45 * apart);
  await expect(table(page)).toHaveAttribute('data-decisions', '1');
  await expect(table(page)).not.toHaveAttribute('data-busy');
  const after = await open.allTextContents();
  expect(before.filter((place) => !after.includes(place))).toEqual([before[here]]);
});

test('scores come with the words that the author gives', async ({ page }) => {
  await start(page, 'board/war/replacement/eliminate/target/Mini Wars');
  await expect(page.locator('.player .score').first()).toHaveText(/^\d+ Gold$/);
});

test('the board stays where it is while choices come and go', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 667 });
  await start(page, 'board/war/replacement/checkmate/chess/Acedrex de los Cuatros Tiempos');
  await expect(page.locator('.choices ul.many')).toBeVisible();
  const bets = await page.locator('.board').boundingBox();
  for (let bet = 0; bet < 4; bet++) await decide(page);
  await expect(page.locator('.choices ul')).toHaveCount(0);
  expect(await page.locator('.board').boundingBox()).toEqual(bets);
});

test('a game that nobody plays goes on step by step', async ({ page }) => {
  await page.goto(`./${path('simulation/Game of Life')}`);
  await expect(page.getByRole('button', { name: 'Play', exact: true })).toBeEnabled();
  await expect(page.getByRole('group', { name: 'Who plays' })).toHaveCount(0);
  await start(page, 'simulation/Game of Life');
  await expect(page.locator('.status')).toHaveText('The game runs by itself');
  await decide(page);
  await expect(table(page)).toHaveAttribute('data-decisions', '1');
});

test('coordinates are written around the board if a player asks for them', async ({ page }) => {
  await page.goto('./');
  await page.getByRole('link', { name: 'Settings' }).click();
  await page.getByRole('checkbox', { name: 'Show coordinates' }).check();
  await start(page, 'board/war/replacement/checkmate/chess/Chess');
  const letters = page.locator('.board svg text');
  await expect(letters.filter({ hasText: /^[A-H]$/ })).toHaveCount(8);
  await page.reload();
  await expect(letters.filter({ hasText: /^[1-8]$/ })).toHaveCount(8);
});

test('marks of what can be done are left out if a player does not want them', async ({ page }) => {
  const MARKS = ['target', 'taken', 'edge'].map((role) => `.board svg [style*="--role-${role})"]`);
  const marks = page.locator(MARKS.join());
  await start(page, 'board/war/leaping/diagonal/English Draughts');
  expect(await marks.count()).toBeGreaterThan(0);
  await page.goto('./#/settings');
  await page.getByRole('checkbox', { name: 'Show where pieces can go' }).uncheck();
  await page.goBack();
  await expect(table(page)).toBeVisible();
  await expect(marks).toHaveCount(0);
});

test('choices that look alike say what they do', async ({ page }) => {
  await start(page, 'dominoes/Block');
  await take(page);
  const open = page.locator('[role=option][data-use=open]');
  for (const panel of ['hand', 'board']) {
    const { x, y } = await middle(open.first());
    await page.mouse.click(x, y);
    await expect(page.locator('[role=option][aria-selected=true]'), panel).not.toHaveCount(0);
  }
  const choices = await page.locator('.choices ul button').allTextContents();
  expect(new Set(choices).size).toBe(4);
  for (const choice of choices) expect(choice).toContain('(Reaches ');
  await page.locator('.choices ul button').first().click();
  await expect(page.locator('.pass')).toBeVisible();
});

test('a hand can be touched while a piece still slides out of it', async ({ page }) => {
  await start(page, 'board/space/line/Order and Chaos');
  const open = page.locator('[role=option][data-use=open]');
  const touch = async (spot: Locator) => {
    const before = await revision(page);
    const { x, y } = await middle(spot);
    await page.mouse.click(x, y);
    await expect.poll(() => revision(page)).toBeGreaterThan(before);
  };
  for (let turn = 0; turn < 4; turn++) {
    await touch(open.first());
    await expect(page.locator('[role=option][aria-selected=true]')).toHaveCount(1);
    await touch(open.last());
    await expect(table(page)).toHaveAttribute('data-decisions', String(turn + 1));
  }
});

test('a table longer than the screen keeps the turn and the buttons in sight', async ({ page }) => {
  for (const viewport of [
    { width: 667, height: 375 },
    { width: 320, height: 568 },
  ]) {
    await page.setViewportSize(viewport);
    await start(page, 'math/So Long Sucker');
    for (const top of [0, 1000]) {
      await page.evaluate((top) => scrollTo(0, top), top);
      await expect(page.locator('.status')).toBeInViewport({ ratio: 1 });
      await expect(page.getByRole('button', { name: 'More' })).toBeInViewport({ ratio: 1 });
    }
  }
});

test('a table that fits on the screen does not scroll', async ({ page }) => {
  for (const viewport of [
    { width: 1280, height: 800 },
    { width: 667, height: 375 },
    { width: 390, height: 844 },
    { width: 320, height: 568 },
  ]) {
    await page.setViewportSize(viewport);
    await start(page, 'board/war/replacement/checkmate/chess/Chess');
    const tall = await page.evaluate(() => document.documentElement.scrollHeight);
    expect(tall, `at ${viewport.width}`).toBe(viewport.height);
  }
});

/** How far apart the two closest places are on the screen. */
const closest = (page: Page) =>
  page.locator('[role=listbox][aria-label=Board] [role=option]').evaluateAll((options) => {
    const places = options.map((option) => option.getBoundingClientRect());
    const apart = places.flatMap((one, at) =>
      places.slice(at + 1).map((other) => Math.hypot(one.x - other.x, one.y - other.y)),
    );
    return Math.min(...apart.filter((away) => away > 0));
  });

test('a board with small places can be enlarged until a finger fits', async ({ page }) => {
  for (const [id, width, height] of [
    ['board/sow/two_rows/En Gehe', 375, 667],
    ['board/war/replacement/checkmate/shogi/Taikyoku Shogi', 667, 375],
  ] as const) {
    await page.setViewportSize({ width, height });
    await start(page, id);
    const before = await closest(page);
    expect(before).toBeLessThan(20);
    const box = await page.locator('.surface').boundingBox();
    if (!box) throw new Error('No board');
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    for (let turn = 0; turn < 30; turn++) await page.mouse.wheel(0, -300);
    await expect.poll(() => closest(page), { message: id }).toBeGreaterThan(43);
    expect(await closest(page)).toBeLessThan(120);
  }
});
