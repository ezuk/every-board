/** What a player relies on: seeing, touching, being told, and being able to change their mind. */
import { expect, test, type Page } from '@playwright/test';

import {
  ALWAYS_ENDS,
  FILLED,
  PLACING,
  begin,
  middle,
  openFiles,
  path,
  revision,
  settled,
  start,
  table,
} from './app.ts';

const LARGE = 'board/war/replacement/checkmate/shogi/Taikyoku Shogi';
const HEX = 'board/space/connection/Hex';

const open = (page: Page) => page.locator('[role=option][data-use=open]');
const picked = (page: Page) => page.locator('[role=option][aria-selected=true]');
const choices = (page: Page) => page.locator('.choices ul button');

async function click(page: Page, at: { x: number; y: number }) {
  const before = await revision(page);
  await page.mouse.click(at.x, at.y);
  await settled(page, before);
}

test('a game says who made it, and the settings what stays here', async ({ page }) => {
  await openMine(page, PLACING);
  await expect(page.locator('.page dl')).toContainText('Described byNobody');
  await page.goto(`./${path('board/space/line/Tic-Tac-Toe')}`);
  await expect(page.locator('.page dl')).toContainText(/Origin|Author|Sources/);
  await page.goto('./#/settings');
  await expect(page.getByText('Nothing leaves this device.')).toBeVisible();
});

/** Opens a file of the player's own from the library. */
async function openMine(page: Page, text: string) {
  await page.goto('./');
  await openFiles(page, { 'Mine.lud': text, 'Filled.def': FILLED });
  await expect(page.locator('.page')).toBeVisible();
}

test('a file that was changed is read again under the same name', async ({ page }) => {
  await openMine(page, PLACING);
  await expect(page.locator('.page')).toContainText('Fill the board.');
  await openFiles(page, {
    'Mine.lud': PLACING.replace('Fill the board.', 'Fill it all.'),
    'Filled.def': FILLED,
  });
  await expect(page.locator('.page')).toContainText('Fill it all.');
});

test('undo against the computer is explained', async ({ page }) => {
  await start(page, ALWAYS_ENDS, ['human', 'computer']);
  await page.getByRole('button', { name: 'More' }).click();
  await expect(page.getByRole('dialog', { name: 'More' })).toContainText(
    'Undo takes back your last move and the answer to it.',
  );
  await start(page, ALWAYS_ENDS);
  await page.getByRole('button', { name: 'More' }).click();
  await expect(page.getByRole('dialog', { name: 'More' })).not.toContainText('Undo takes back');
});

/** A game in which a pass, a swap, a promotion and a removal are all possible at once. */
const CHOICES = `(game "Choices" (players 2)
  (equipment {(board (square 3)) (piece "Man" Each) (piece "Queen" Each) (piece "Rook" Each)})
  (rules
    (start {(place "Man1" {0}) (place "Man2" {8})})
    (play (or {
      (move Add (piece (id "Man" Mover)) (to (sites Empty)))
      (move Promote 0 (piece {"Queen" "Rook"}) Mover)
      (move Pass)
      (move Swap Players P1 P2)
      (move Remove (sites Occupied by:Next))
    }))
    (end (if (is Full) (result Mover Win)))))`;

test('a pass, a swap, a promotion and a removal can be chosen, and nothing is forced', async ({
  page,
}) => {
  await openMine(page, CHOICES);
  await begin(page, ['human', 'human']);
  await expect(table(page)).toBeVisible();
  await expect(choices(page)).toHaveText(['Pass', 'Swap sides']);
  // The piece that can be promoted: both pieces that it can become are offered by name.
  await click(page, await middle(open(page).filter({ hasText: 'on A1' })));
  await expect(choices(page)).toHaveText(['Promote to queen', 'Promote to rook']);
  await expect(table(page)).toHaveAttribute('data-decisions', '0');
  await choices(page).filter({ hasText: 'rook' }).click();
  await expect(table(page)).toHaveAttribute('data-decisions', '1');
  // The other player can take the new rook or promote there, so a touch only offers both.
  await click(page, await middle(open(page).filter({ hasText: 'Player 1 rook on A1' })));
  await expect(choices(page)).toHaveText(['Promote to queen', 'Promote to rook', 'Take A1']);
  await expect(table(page)).toHaveAttribute('data-decisions', '1');
  await choices(page).filter({ hasText: 'Take A1' }).click();
  await expect(table(page)).toHaveAttribute('data-decisions', '2');
  await expect(page.locator('[role=option]').first()).toHaveText('A1, empty');
  await choices(page).filter({ hasText: 'Pass' }).click();
  await expect(table(page)).toHaveAttribute('data-decisions', '3');
  await choices(page).filter({ hasText: 'Swap sides' }).click();
  await expect(table(page)).toHaveAttribute('data-decisions', '4');
});

test.describe('by touch', () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 780 } });

  test('a piece that was picked can be let go', async ({ page }) => {
    await start(page, ALWAYS_ENDS);
    const tap = async (at: { x: number; y: number }) => {
      const before = await revision(page);
      await page.touchscreen.tap(at.x, at.y);
      await settled(page, before);
    };
    const piece = await middle(open(page).first());
    await tap(piece);
    await expect(picked(page)).toHaveCount(1);
    await tap(piece);
    await expect(picked(page)).toHaveCount(0);
    await tap(piece);
    await expect(picked(page)).toHaveCount(1);
    // Beside every place.
    const box = await page.locator('.board').boundingBox();
    if (!box) throw new Error('There is no board');
    await tap({ x: box.x + 2, y: box.y + 2 });
    await expect(picked(page)).toHaveCount(0);
    await expect(table(page)).toHaveAttribute('data-decisions', '0');
  });
});

/** What the board shows of its panel. */
const view = (page: Page) => page.locator('.board svg[data-panel]').getAttribute('viewBox');

const boardBox = async (page: Page) => {
  const box = await page.locator('.board').boundingBox();
  if (!box) throw new Error('There is no board');
  return box;
};

test('the wheel looks closer, a drag moves the board, and neither makes a move', async ({
  page,
}) => {
  await start(page, LARGE);
  const whole = await view(page);
  const box = await boardBox(page);
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
  await page.mouse.move(x, y);
  await page.mouse.wheel(0, -600);
  await expect.poll(() => view(page)).not.toBe(whole);
  const closer = await view(page);
  await page.mouse.down();
  await page.mouse.move(x + 80, y + 60, { steps: 5 });
  await page.mouse.up();
  await expect.poll(() => view(page)).not.toBe(closer);
  await page.getByRole('button', { name: 'Whole board' }).click();
  await expect.poll(() => view(page)).toBe(whole);
  await expect(table(page)).toHaveAttribute('data-decisions', '0');
  await expect(picked(page)).toHaveCount(0);
});

test.describe('two fingers', () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 780 } });

  test('look closer and make no move', async ({ page, context, browserName }) => {
    // Only Chromium can be given two real fingers.
    test.skip(browserName !== 'chromium');
    await start(page, LARGE);
    const whole = await view(page);
    const box = await boardBox(page);
    const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
    const devtools = await context.newCDPSession(page);
    const fingers = (type: 'touchStart' | 'touchMove' | 'touchEnd', apart: number) =>
      devtools.send('Input.dispatchTouchEvent', {
        type,
        touchPoints:
          type === 'touchEnd'
            ? []
            : [
                { x: x - apart, y, id: 1 },
                { x: x + apart, y, id: 2 },
              ],
      });
    await fingers('touchStart', 20);
    for (const apart of [40, 70, 110]) await fingers('touchMove', apart);
    await fingers('touchEnd', 0);
    await expect.poll(() => view(page)).not.toBe(whole);
    await expect(page.getByRole('button', { name: 'Whole board' })).toBeVisible();
    await expect(table(page)).toHaveAttribute('data-decisions', '0');
  });
});

/** Touches places in the middle of what is shown, and sees that each gets the piece. */
async function lands(page: Page, turns: number) {
  const box = await boardBox(page);
  for (let turn = 0; turn < turns; turn++) {
    const decisions = Number(await table(page).getAttribute('data-decisions'));
    const before = await open(page).allTextContents();
    const places = await open(page).all();
    let at = -1;
    for (const [number, place] of places.entries()) {
      const spot = await place.boundingBox();
      if (!spot) continue;
      const inside = (value: number, from: number, size: number) =>
        value > from + size * 0.2 && value < from + size * 0.8;
      if (inside(spot.x, box.x, box.width) && inside(spot.y, box.y, box.height)) {
        at = number;
        break;
      }
    }
    expect(at).toBeGreaterThanOrEqual(0);
    await click(page, await middle(open(page).nth(at)));
    await expect(table(page)).toHaveAttribute('data-decisions', String(decisions + 1));
    const after = await open(page).allTextContents();
    expect(before.filter((place) => !after.includes(place))).toEqual([before[at]]);
  }
}

for (const scale of [1, 2, 3]) {
  test.describe(`at ${scale} pixels to the point`, () => {
    test.use({ deviceScaleFactor: scale });

    test('a touch means the place under it, upright, lying and zoomed in', async ({ page }) => {
      for (const viewport of [
        { width: 390, height: 844 },
        { width: 844, height: 390 },
      ]) {
        await page.setViewportSize(viewport);
        await start(page, HEX);
        await lands(page, 2);
        const whole = await view(page);
        const box = await boardBox(page);
        await page.mouse.move(box.x + box.width * 0.45, box.y + box.height * 0.45);
        await page.mouse.wheel(0, -500);
        await expect.poll(() => view(page)).not.toBe(whole);
        await lands(page, 2);
      }
    });
  });
}

test('a browser that lacks what is needed is told so', async ({ page }) => {
  await page.addInitScript(() => Reflect.deleteProperty(window, 'WebAssembly'));
  await page.goto('./');
  await expect(page.getByRole('heading')).toContainText('This browser cannot run');
  await expect(page.getByRole('alert')).toContainText('use a current');
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });

  test('the page says that it is needed', async ({ page }) => {
    await page.goto('./');
    await expect(page.locator('body')).toContainText('needs JavaScript', { useInnerText: true });
  });
});
