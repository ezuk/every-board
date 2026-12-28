/** What happens to a game when the browser, its storage or the player gets in the way. */
import { expect, test, type Page } from '@playwright/test';

import { ALWAYS_ENDS, WITH_OPTIONS, middle, move, path, start, status } from './app.ts';

const continued = (page: Page) => page.getByRole('region', { name: 'Continue' });

test('the table leads back to the library', async ({ page }) => {
  await page.goto('./');
  await page.getByRole('link', { name: /^Clobber/ }).click();
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  await page.getByRole('button', { name: 'Back to the library' }).click();
  await expect(page.getByRole('heading', { name: 'All games' })).toBeVisible();
  await expect(page.locator('.page')).toHaveCount(0);
  await expect(continued(page)).toContainText('Not started');
});

test('one press starts a good first game', async ({ page }) => {
  await page.goto('./');
  await page.getByRole('button', { name: 'Try a game' }).click();
  await expect(status(page)).toHaveText('Your move');
  await expect(page.getByRole('list', { name: 'Other players' })).toContainText('Computer');
  await page.getByRole('button', { name: 'Back to the library' }).click();
  await expect(continued(page).getByRole('link')).toHaveCount(1);
});

test('saved games that cannot be deleted are said to be there still', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await page.evaluate(() => {
    IDBObjectStore.prototype.clear = () => {
      throw new DOMException('no', 'UnknownError');
    };
  });
  await page.getByRole('button', { name: 'Back to the library' }).click();
  await page.getByRole('link', { name: 'Settings' }).click();
  await page.getByRole('button', { name: 'Delete all saved games' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Delete all' }).click();
  await expect(page.getByRole('alert')).toContainText('could not be deleted');
  await expect(page.getByText('1 saved game.')).toBeVisible();
});

test('a move is kept if the player leaves in the same moment', async ({ page }) => {
  await page.goto('./');
  await start(page, ALWAYS_ENDS);
  await move(page);
  const spots = page.locator('[role=option][data-use=open]');
  await expect(status(page)).toHaveText('Player 2 to move');
  const { x, y } = await middle(spots.first());
  await page.mouse.click(x, y);
  await expect(page.locator('[role=option][aria-selected=true]')).toHaveCount(1);
  const goal = await middle(spots.first());
  await page.evaluate(({ x, y }) => {
    const surface = document.querySelector('.surface');
    // Only a real pointer can be captured.
    if (surface) surface.setPointerCapture = () => {};
    for (const type of ['pointerdown', 'pointerup']) {
      const at = { clientX: x, clientY: y, isPrimary: true, pointerId: 1, bubbles: true };
      surface?.dispatchEvent(new PointerEvent(type, at));
    }
    document.querySelector<HTMLButtonElement>('.head button')?.click();
  }, goal);
  await expect(continued(page)).toContainText('2 moves');
});

test('a storage that the browser has closed is opened again', async ({ page }) => {
  await page.addInitScript(() => {
    // eslint-disable-next-line @typescript-eslint/unbound-method
    const open = IDBFactory.prototype.open;
    IDBFactory.prototype.open = function (...args) {
      const request = open.apply(this, args);
      addEventListener('storage-lost', () => request.result.close());
      return request;
    };
  });
  await start(page, ALWAYS_ENDS);
  await page.evaluate(() => dispatchEvent(new Event('storage-lost')));
  await move(page);
  await expect(status(page)).toHaveText('Player 2 to move');
  await expect(page.locator('.table')).not.toHaveAttribute('data-busy');
  await expect(page.getByText('could not store')).toHaveCount(0);
  await page.reload();
  await expect(status(page)).toHaveText('Player 2 to move');
});

test('a full storage is said, and the game goes on', async ({ page }) => {
  await page.addInitScript(() => {
    IDBObjectStore.prototype.put = () => {
      throw new DOMException('full', 'QuotaExceededError');
    };
  });
  await start(page, ALWAYS_ENDS);
  await expect(page.getByText('This browser could not store the game')).toBeVisible();
  await move(page);
  await expect(status(page)).toHaveText('Player 2 to move');
});

test('a damaged save is listed, explained and can be deleted', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await expect(status(page)).toBeVisible();
  await page.evaluate(async () => {
    const [{ name = '' } = {}] = await indexedDB.databases();
    const database = await new Promise<IDBDatabase>((done) => {
      const request = indexedDB.open(name);
      request.onsuccess = () => done(request.result);
    });
    const [table = ''] = database.objectStoreNames;
    const store = database.transaction(table, 'readwrite').objectStore(table);
    await new Promise((done) => {
      store.put({
        key: 'b'.repeat(32),
        name: 'Broken',
        game: null,
        save: null,
        updated: 1,
      }).onsuccess = done;
    });
    database.close();
  });
  await page.goto('./');
  await page.reload();
  await expect(continued(page).getByRole('link')).toHaveCount(2);
  await continued(page)
    .getByRole('link', { name: /Broken/ })
    .click();
  await expect(page.getByRole('alert')).toContainText('This saved game is damaged');
  await page.getByRole('button', { name: 'Delete' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
  await expect(continued(page).getByRole('link')).toHaveCount(1);
});

test('the board stays in place while another option is set up', async ({ page }) => {
  await page.goto(`./${path(WITH_OPTIONS)}`);
  const play = page.getByRole('button', { name: 'Play', exact: true });
  await expect(play).toBeEnabled();
  await page.evaluate(() => {
    const seen = { gone: false };
    Object.assign(window, { seen });
    new MutationObserver(() => {
      if (!document.querySelector('.preview svg')) seen.gone = true;
    }).observe(document.body, { childList: true, subtree: true });
  });
  await page.getByRole('combobox', { name: /Board Size/ }).selectOption({ label: '4x4' });
  await expect(play).toBeEnabled();
  expect(
    await page.evaluate(() => (window as unknown as { seen: { gone: boolean } }).seen.gone),
  ).toBe(false);
});

test('a game in progress is shown as it stands', async ({ page }) => {
  const art = () => continued(page).locator('.thumbnail svg').innerHTML();
  await page.goto('./');
  await start(page, ALWAYS_ENDS);
  await page.getByRole('button', { name: 'Back to the library' }).click();
  const opening = await art();
  await continued(page).getByRole('link').click();
  await expect(status(page)).toHaveText('Player 1 to move');
  await move(page);
  await expect(status(page)).toHaveText('Player 2 to move');
  await page.getByRole('button', { name: 'Back to the library' }).click();
  await expect(continued(page)).toContainText('1 move');
  expect(await art()).not.toBe(opening);
});
