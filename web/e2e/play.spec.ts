import { expect, test, type Locator } from '@playwright/test';

import {
  ALWAYS_ENDS,
  SECRET,
  board,
  middle,
  move,
  numbers,
  path,
  playOut,
  revision,
  settled,
  start,
  status,
  table,
} from './app.ts';

const OVER = /wins|Draw/;
const CORE = [
  'board/space/line/Tic-Tac-Toe',
  'board/space/connection/Hex',
  'board/war/leaping/diagonal/English Draughts',
  'board/war/replacement/checkmate/chess/Chess',
  'board/sow/two_rows/Oware',
  'board/race/escape/Backgammon',
];

test('a whole game by mouse', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await playOut(page, async (spot) => {
    const { x, y } = await middle(spot);
    await page.mouse.click(x, y);
  });
  await expect(status(page)).toHaveText(OVER);
  await page.getByRole('button', { name: 'Play again' }).click();
  await expect(status(page)).toHaveText('Player 1 to move');
});

test('a game starts although it is chosen again while it is set up', async ({ page }) => {
  await page.goto(`./${path(ALWAYS_ENDS)}`);
  await expect(page.getByRole('button', { name: 'Play', exact: true })).toBeEnabled();
  await page.getByRole('searchbox').fill('Clobber');
  await expect(page.locator('.cards a').first()).toContainText('Clobber');
  await page.evaluate(() => {
    document.querySelector<HTMLElement>('.play button')?.click();
    document.querySelector<HTMLElement>('.cards a')?.click();
  });
  await expect(table(page)).toBeVisible();
});

test.describe('touch', () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 780 } });

  test('a whole game by touch alone', async ({ page }) => {
    await start(page, ALWAYS_ENDS);
    await playOut(page, async (spot) => {
      const { x, y } = await middle(spot);
      await page.touchscreen.tap(x, y);
    });
    await expect(status(page)).toHaveText(OVER);
  });

  // The six games that the core was proved on.
  for (const id of CORE) {
    test(`${id.split('/').pop()} is played to its end by touch`, async ({ page }) => {
      test.slow();
      await start(page, id);
      const tap = async (spot: Locator) => {
        await spot.evaluate((element) => element.scrollIntoView({ block: 'nearest' }));
        const { x, y } = await middle(spot);
        await page.touchscreen.tap(x, y);
      };
      await playOut(page, tap, 3000);
      await expect(status(page)).toHaveText(OVER);
    });
  }
});

test('a whole game by keyboard alone', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await board(page).focus();
  const current = async () => {
    const id = await board(page).getAttribute('aria-activedescendant');
    return page.locator(`[id="${id}"]`);
  };
  const over = page.getByRole('button', { name: 'Play again' });
  const pick = numbers(3);
  for (let step = 0; step < 100 && !(await over.isVisible()); step++) {
    const before = await revision(page);
    await page.keyboard.press('Enter');
    await settled(page, before);
    // Picking a piece leaves the keyboard on it. The arrows lead to where it can go.
    const open = page.locator('[role=option][data-use=open]');
    const goal = await middle(open.nth(pick(await open.count())));
    for (let press = 0; press < 12; press++) {
      if ((await (await current()).getAttribute('data-use')) === 'open') break;
      const at = await middle(await current());
      const [dx, dy] = [goal.x - at.x, goal.y - at.y];
      const key =
        Math.abs(dy) > Math.abs(dx) ? (dy < 0 ? 'Up' : 'Down') : dx < 0 ? 'Left' : 'Right';
      await page.keyboard.press(`Arrow${key}`);
      await page.evaluate(() => new Promise(requestAnimationFrame));
      await page.evaluate(() => new Promise(requestAnimationFrame));
    }
    await expect(await current()).toHaveAttribute('data-use', 'open');
    const picked = await revision(page);
    await page.keyboard.press('Enter');
    await settled(page, picked);
    if (await over.isVisible()) break;
    await expect(board(page)).toBeFocused();
  }
  await expect(status(page)).toHaveText(OVER);
});

test('escape lets go, U takes back and R does again', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await board(page).focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('[role=option][aria-selected=true]')).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(page.locator('[role=option][aria-selected=true]')).toHaveCount(0);
  await move(page);
  await expect(status(page)).toHaveText('Player 2 to move');
  await page.keyboard.press('u');
  await expect(status(page)).toHaveText('Player 1 to move');
  // The game is being stored.
  await expect(table(page)).not.toHaveAttribute('data-busy');
  await page.keyboard.press('r');
  await expect(status(page)).toHaveText('Player 2 to move');
});

test('the keyboard goes where the player is needed', async ({ page }) => {
  await page.goto(`./${path(ALWAYS_ENDS)}`);
  await expect(page.getByRole('heading', { name: 'Clobber' })).toBeFocused();
  const play = page.getByRole('button', { name: 'Play', exact: true });
  await expect(play).toBeEnabled();
  await play.press('Enter');
  await expect(board(page)).toBeFocused();
  const more = page.getByRole('button', { name: 'More' });
  await more.press('Enter');
  await expect(page.getByRole('dialog', { name: 'More' })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(more).toBeFocused();
});

test('the keyboard never loses its place', async ({ page }) => {
  await start(page, 'dominoes/Block');
  const pass = page.locator('.pass button.main');
  const selected = page.locator('[role=option][aria-selected=true]');
  await expect(pass).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(board(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(selected).toHaveCount(1);
  // In a wide window the hand lies to the right of the board.
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('Enter');
  await expect(selected).toHaveCount(2);
  const choice = page.locator('.choices ul button').first();
  await choice.press('Enter');
  await expect(page.getByRole('heading', { name: 'Player 2’s turn' })).toBeVisible();
  await expect(pass).toBeFocused();
});

test('undo can be pressed again and again', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await move(page);
  await expect(status(page)).toHaveText('Player 2 to move');
  await move(page);
  await expect(table(page)).toHaveAttribute('data-decisions', '2');
  const undo = page.getByRole('button', { name: 'Undo' });
  await undo.press('Enter');
  await expect(table(page)).toHaveAttribute('data-decisions', '1');
  await expect(table(page)).not.toHaveAttribute('data-busy');
  await expect(undo).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(table(page)).toHaveAttribute('data-decisions', '0');
  await expect(board(page)).toBeFocused();
});

test('a mouse leaves no mark of the keyboard', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await expect(board(page)).toBeFocused();
  await expect(page.locator('.cursor')).toHaveCount(0);
  expect(await board(page).evaluate((element) => element.matches(':focus-visible'))).toBe(false);
});

test('the computer answers, and undo takes both moves back', async ({ page }) => {
  await start(page, ALWAYS_ENDS, ['human', 'computer']);
  await move(page);
  await expect(page.getByText('Thinking…')).toBeVisible();
  await expect(status(page)).toHaveText('Your move');
  await expect(table(page)).not.toHaveAttribute('data-busy');
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(status(page)).toHaveText('Your move');
  await expect(page.getByRole('button', { name: 'Undo' })).toBeDisabled();
  await page.getByRole('button', { name: 'Redo' }).click();
  await expect(page.getByRole('button', { name: 'Redo' })).toBeDisabled();
  await expect(status(page)).toHaveText('Your move');
});

test('a whole game against the computer', async ({ page }) => {
  await start(page, ALWAYS_ENDS, ['human', 'computer']);
  await playOut(page, async (spot) => {
    const { x, y } = await middle(spot);
    await page.mouse.click(x, y);
  });
  await expect(status(page)).toHaveText(OVER);
});

test('the computer stops when the player takes back', async ({ page }) => {
  await start(page, ALWAYS_ENDS, ['human', 'computer']);
  await move(page);
  await expect(page.getByText('Thinking…')).toBeVisible();
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(status(page)).toHaveText('Your move');
  // Nothing late arrives.
  await page.waitForTimeout(1500);
  await expect(page.getByRole('button', { name: 'Undo' })).toBeDisabled();
});

test('players of one colour are told apart by their pieces', async ({ page }) => {
  await start(page, 'board/war/replacement/checkmate/shogi/Shogi');
  const tokens = page.locator('.player svg.token');
  await expect(tokens).toHaveCount(2);
  const [first, second] = await tokens.evaluateAll((all) => all.map((each) => each.innerHTML));
  expect(first).not.toBe(second);
  await expect(page.locator('.player .swatch')).toHaveCount(0);
});

test('by night the board is of wood, and the game goes on where it is', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await start(page, ALWAYS_ENDS);
  const colours = () =>
    page
      .locator('.board svg path')
      .evaluateAll((all) => [...new Set(all.map((each) => getComputedStyle(each).fill))].join());
  const grain = page.locator('.board .grain');
  const [day, before] = [await colours(), await revision(page)];
  await expect(grain).toHaveCount(0);
  await page.emulateMedia({ colorScheme: 'dark' });
  await expect(grain).not.toHaveCount(0);
  expect(await colours()).not.toBe(day);
  expect(await revision(page)).toBe(before);
});

test('moves so far, an earlier position, players and restart', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await move(page);
  await page.getByRole('button', { name: 'More' }).click();
  await page.getByRole('button', { name: 'Moves so far' }).click();
  await page.getByRole('dialog').getByRole('listitem').getByRole('button').first().click();
  await expect(page.getByRole('dialog', { name: 'After move 1' })).toBeVisible();
  await page.getByRole('button', { name: 'Back to the game' }).click();
  await expect(page.locator('dialog')).toHaveCount(0);
  await page.getByRole('button', { name: 'Rules' }).click();
  await expect(page.getByRole('dialog', { name: 'Rules' })).toContainText(/\w{5}/);
  await page.goBack();
  await expect(page.locator('dialog')).toHaveCount(0);
  await page.getByRole('button', { name: 'More' }).click();
  await page.getByRole('button', { name: 'Restart' }).click();
  await expect(page.getByRole('dialog', { name: 'Start this game again?' })).toBeVisible();
  await page.getByRole('dialog').getByRole('button', { name: 'Restart' }).click();
  await expect(page.getByRole('button', { name: 'Undo' })).toBeDisabled();
  // Now there is nothing to lose.
  await page.getByRole('button', { name: 'More' }).click();
  await page.getByRole('button', { name: 'Delete' }).click();
  await expect(page.getByRole('heading', { name: 'All games' })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Continue' })).toHaveCount(0);
});

test('a game with secrets passes the device and paints nothing meanwhile', async ({ page }) => {
  await start(page, SECRET);
  await expect(page.getByRole('heading', { name: 'Player 1’s turn' })).toBeVisible();
  // Every page holds the patterns of wood and light, which say nothing about the game.
  await expect(page.locator('svg:not(.finishes)')).toHaveCount(0);
  await expect(page.locator('svg.finishes > :not(defs)')).toHaveCount(0);
  await page.getByRole('button', { name: 'I am Player 1' }).click();
  await expect(table(page)).toBeVisible();
  const before = await revision(page);
  const choice = page.locator('.choices ul button');
  if (await choice.count()) await choice.first().click();
  else {
    const { x, y } = await middle(page.locator('[role=option][data-use=open]').first());
    await page.mouse.click(x, y);
  }
  await expect
    .poll(async () => (await page.locator('.pass').count()) > 0 || (await revision(page)) > before)
    .toBe(true);
});
