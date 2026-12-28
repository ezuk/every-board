/** What the tests do with the site, as a player does it. */
import { expect, type Locator, type Page } from '@playwright/test';

/** Games of the collection that this version of the engine can play. */
export const ALWAYS_ENDS = 'board/war/replacement/stalemate/Clobber';
export const SECRET = 'math/Iterated Prisoners Dilemma';
export const WITH_OPTIONS = 'board/race/escape/Dodgem';

export const path = (id: string) => `#/game/${id.split('/').map(encodeURIComponent).join('/')}`;

/** Opens a game of the library and starts it. People play whoever is not mentioned. */
export async function start(page: Page, id: string, seats: string[] = [], site = './') {
  await page.goto(`${site}${path(id)}`);
  await begin(page, seats);
}

/** Starts the game whose page is open. */
export async function begin(page: Page, seats: string[] = []) {
  const play = page.getByRole('button', { name: 'Play', exact: true });
  await expect(play).toBeEnabled();
  const who = page.getByRole('group', { name: 'Who plays' });
  const each = who.getByText('Choose for each player');
  if (await each.isVisible()) await each.click();
  const menus = who.getByRole('combobox');
  const players = await menus.count();
  for (let at = 0; at < players; at++) await menus.nth(at).selectOption(seats[at] ?? 'human');
  await play.click();
  await expect(page.locator('.table, .pass')).toBeVisible();
}

export const table = (page: Page) => page.locator('.table');
export const board = (page: Page) => page.getByRole('listbox', { name: 'Board' });
export const status = (page: Page) => page.locator('.status');

/** Not a number while the device is passed on, when there is no table. */
export const revision = (page: Page) =>
  table(page).evaluateAll(([shown]) =>
    Number((shown as HTMLElement | undefined)?.dataset.revision),
  );

/** Waits until the table shows a newer position and is ready for the next step. */
export async function settled(page: Page, after: number) {
  await expect.poll(() => revision(page)).toBeGreaterThan(after);
  await expect(table(page)).not.toHaveAttribute('data-busy');
}

/** A repeatable source of numbers, so that a failing game can be played again. */
export function numbers(seed: number) {
  let state = seed;
  return (below: number) => {
    state = (state * 48271) % 2147483647;
    return state % below;
  };
}

/**
 * Plays until the game is over, choosing at random among what can be done. `press` touches a place
 * the way the test is about.
 */
export async function playOut(page: Page, press: (spot: Locator) => Promise<void>, steps = 400) {
  const pick = numbers(7);
  const pass = page.locator('.pass button.main');
  for (let step = 0; step < steps; step++) {
    if (await pass.isVisible()) await pass.click();
    if (await page.getByRole('button', { name: 'Play again' }).isVisible()) return step;
    const before = await revision(page);
    const choice = page.locator('.choices ul button');
    if (await choice.count()) {
      await choice.nth(pick(await choice.count())).click();
    } else {
      const open = page.locator('[role=option][data-use=open]');
      await press(open.nth(pick(await open.count())));
    }
    await settled(page, before);
  }
  throw new Error('The game did not end');
}

export async function middle(spot: Locator) {
  // The board takes the room that choices leave when they go, one frame later.
  await spot.evaluate(
    () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))),
  );
  // The option lies over its place on the board.
  const box = await spot.boundingBox();
  if (!box) throw new Error('The place is not on the screen');
  return { x: box.x, y: box.y };
}

/** Makes a move by picking a piece and touching where it goes. */
export async function move(page: Page) {
  for (let touch = 0; touch < 2; touch++) {
    const before = await revision(page);
    const { x, y } = await middle(page.locator('[role=option][data-use=open]').first());
    await page.mouse.click(x, y);
    // Not waiting for the computer, which may answer now.
    await expect.poll(() => revision(page)).toBeGreaterThan(before);
  }
}

export const openFiles = (page: Page, files: Record<string, string>) =>
  page.getByTestId('file').setInputFiles(
    Object.entries(files).map(([name, text]) => ({
      name,
      mimeType: 'text/plain',
      buffer: Buffer.from(text),
    })),
  );

export const PLACING = `(game "Fill Up" (players 2)
  (equipment {(board (square 3)) (piece "Disc" P1) (piece "Cross" P2)})
  (rules (play (move Add (to (sites Empty)))) (end ("Filled" (result Mover Win)))))
(metadata (info {(description "Fill the board.") (credit "Nobody")}))`;
export const FILLED = '(define "Filled" (if (is Full) #1))';
