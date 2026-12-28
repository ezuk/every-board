/** What a player sends when something is wrong. */
import { readFile } from 'node:fs/promises';
import { expect, test, type Page } from '@playwright/test';

import { ALWAYS_ENDS, move, openFiles, start, status } from './app.ts';

/** Saves the report that is open and returns its text. */
async function saved(page: Page) {
  const waiting = page.waitForEvent('download');
  await page.getByRole('dialog').getByRole('button', { name: 'Save as a file' }).click();
  return readFile(await (await waiting).path(), 'utf8');
}

test('a report holds the words, the moves and a game that opens again', async ({ page }) => {
  await start(page, ALWAYS_ENDS);
  await move(page);
  await page.getByRole('button', { name: 'More' }).click();
  await page.getByRole('button', { name: 'Report a problem' }).click();
  await page.getByLabel('What went wrong?').fill('This piece may not move');
  await expect(page.getByRole('dialog').locator('pre')).toContainText('This piece may not move');
  // The address is only put together for the player, and no file of the site holds it.
  await expect(page.getByRole('dialog')).toContainText(/send it to \w+@\w+\.\w+\./);
  const report = await saved(page);
  expect(report).toContain('This piece may not move');
  expect(report).toContain('Clobber');
  expect(report).toMatch(/website \d{4}-\d\d-\d\d \w{7,}/);
  expect(report).toMatch(/\n1\. Player 1: /);
  await page.goto('./#/');
  await openFiles(page, { 'Report.txt': report });
  await expect(status(page)).toHaveText('Player 2 to move');
});

test('a file that cannot be opened is reported with its text', async ({ page }) => {
  await page.goto('./');
  await openFiles(page, { 'Bad.lud': '(game "Bad" (players 2)\n  (nonsense))' });
  await page.getByRole('button', { name: 'Report a problem' }).click();
  const report = await saved(page);
  expect(report).toContain('(nonsense)');
  expect(report).toMatch(/The app said: .+/);
});
