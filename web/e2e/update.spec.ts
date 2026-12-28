/** A new release of the site arrives while a game is saved. */
import { cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';

import { serve, SUBPATH } from '../tools/serve.ts';
import {
  ALWAYS_ENDS,
  FILLED,
  PLACING,
  begin,
  move,
  openFiles,
  path,
  status,
  table,
} from './app.ts';

const PORT = { chromium: 4401, firefox: 4402, webkit: 4403 };

test('an update keeps the saved game and never mixes two releases', async ({
  page,
  context,
}, info) => {
  const port = PORT[info.project.name as keyof typeof PORT];
  const site = `http://127.0.0.1:${port}${SUBPATH}`;
  const folder = await mkdtemp(join(tmpdir(), 'every-board-'));
  await cp(new URL('../dist', import.meta.url), folder, { recursive: true });
  const server = serve(port, { root: folder });
  try {
    await page.goto(site);
    await page.evaluate(() => navigator.serviceWorker.ready);
    await page.reload();
    await page.goto(`${site}${path(ALWAYS_ENDS)}`);
    await begin(page, ['human', 'human']);
    await move(page);
    await expect(table(page)).not.toHaveAttribute('data-busy');
    const saved = page.url();

    // The second release: another version, and a page that says which it is. The app writes the
    // title of the page itself, so that cannot tell.
    const worker = join(folder, 'sw.js');
    const before = await readFile(worker, 'utf8');
    const after = before.replace(/const VERSION = '\w+'/, "const VERSION = 'second'");
    expect(after).not.toBe(before);
    await writeFile(worker, after);
    const index = join(folder, 'index.html');
    const html = await readFile(index, 'utf8');
    await writeFile(
      index,
      html.replace('</head>', '<meta name="release" content="second"></head>'),
    );

    const releases = () =>
      page.evaluate(async () => (await caches.keys()).map((name) => name.split(' ').pop()));
    await page.evaluate(async () => (await navigator.serviceWorker.ready).update());
    await expect.poll(async () => (await releases()).length).toBe(2);
    // While a page of the first release is open, it stays with the first release.
    await page.goto(site);
    await expect(page.locator('meta[name=release]')).toHaveCount(0);

    // The second one takes over once every page is closed, which the browser does in its own time.
    let next = page;
    await expect
      .poll(async () => {
        await next.close();
        next = await context.newPage();
        await next.goto(site);
        return next.locator('meta[name=release]').count();
      })
      .toBe(1);
    await expect
      .poll(async () =>
        next.evaluate(async () => (await caches.keys()).map((name) => name.split(' ').pop())),
      )
      .toEqual(['second']);
    await context.setOffline(true);
    await next.goto(saved);
    await expect(status(next)).toHaveText('Player 2 to move');
    await expect(table(next)).toHaveAttribute('data-decisions', '1');
    await move(next);
    // And a file of the player's own still opens without a network.
    await next.goto(site);
    await openFiles(next, { 'Mine.lud': PLACING, 'Filled.def': FILLED });
    await expect(next.getByRole('button', { name: 'Play', exact: true })).toBeEnabled();
  } finally {
    server.closeAllConnections();
    server.close();
    await rm(folder, { recursive: true, force: true });
  }
});
