import { cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import type { AddressInfo } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

import {
  ALWAYS_ENDS,
  PLACING,
  SECRET,
  WITH_OPTIONS,
  move,
  openFiles,
  path,
  start,
  status,
} from './app.ts';
import { DIST, SUBPATH, serve } from '../tools/serve.ts';

/** Where to put a screenshot of every screen, to be looked at. */
const SHOTS = process.env['SHOTS'];

/** Goes through every screen and state, and looks at each. */
async function tour(page: Page, look: (name: string) => Promise<void>) {
  await page.goto('./');
  // With large text the boards start far down, and are only painted when they come near.
  await page.locator('.cards li').first().scrollIntoViewIfNeeded();
  await expect(page.locator('.thumbnail[data-painted]').first()).toBeVisible();
  await page.getByRole('searchbox').fill('go');
  await look('library');
  await page.getByRole('searchbox').fill('');
  await page.goto(`./${path(WITH_OPTIONS)}`);
  await expect(page.getByRole('button', { name: 'Play', exact: true })).toBeEnabled();
  await look('game');
  await start(page, ALWAYS_ENDS);
  await look('table');
  await page.getByRole('button', { name: 'More' }).click();
  await look('more');
  await page.getByRole('button', { name: 'Players' }).click();
  await look('players');
  await page.getByRole('button', { name: 'Close' }).click();
  for (const [button, sheet] of [
    ['Moves so far', 'moves'],
    ['Rules', 'rules'],
  ] as const) {
    if (sheet === 'moves') await page.getByRole('button', { name: 'More' }).click();
    await page.getByRole('button', { name: button }).click();
    await expect(page.getByRole('dialog', { name: button })).toBeVisible();
    await look(sheet);
    await page.getByRole('button', { name: 'Close' }).click();
  }
  await page.getByRole('button', { name: 'More' }).click();
  await page.getByRole('button', { name: 'Report a problem' }).click();
  await expect(page.getByRole('dialog').locator('pre')).toHaveCount(1);
  await look('report');
  await page.goto('./');
  // Without the file that defines "Filled".
  await openFiles(page, { 'Incomplete.lud': PLACING });
  await expect(page.getByRole('alert')).toContainText('needs another file');
  await look('cannot');
  await start(page, SECRET);
  await look('pass');
  await page.goto('./#/settings');
  await expect(page.getByRole('heading', { name: 'Settings' })).toBeVisible();
  await look('settings');
  await page.goto('./');
  await openFiles(page, { 'Bad.lud': PLACING.replace('(players 2)', '(players 2') });
  await expect(page.getByRole('alert')).toBeVisible();
  await look('problem');
}

async function accessible(page: Page, name: string) {
  // The search leaves few enough games to check them all.
  const { violations } = await new AxeBuilder({ page }).analyze();
  const found = violations.map(
    (v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`,
  );
  expect(found, name).toEqual([]);
}

for (const scheme of ['light', 'dark'] as const) {
  test(`every screen passes an accessibility check, ${scheme}`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: scheme });
    await page.addInitScript(() => sessionStorage.clear());
    await tour(page, (name) => accessible(page, name));
    const felt = await page.evaluate(
      () => getComputedStyle(document.documentElement).backgroundColor,
    );
    expect(felt).toBe(scheme === 'light' ? 'rgb(255, 255, 255)' : 'rgb(38, 15, 32)');
  });
}

test('every button and menu is large enough for a finger', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 780 });
  await page.addInitScript(() => sessionStorage.clear());
  await tour(page, async (name) => {
    const small = await page.evaluate(() =>
      [...document.querySelectorAll('button, select, label.button, input[type=search]')].flatMap(
        (element) => {
          const { width, height } = element.getBoundingClientRect();
          const hidden = !width || !height || element.closest('[inert]');
          if (hidden || (width >= 43.5 && height >= 43.5)) return [];
          return [`${element.textContent || element.tagName} ${width}x${height}`];
        },
      ),
    );
    expect(small, name).toEqual([]);
  });
});

for (const size of ['100%', '200%']) {
  test(`nothing scrolls sideways at 320 pixels with text at ${size}`, async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 568 });
    await page.addInitScript((size) => {
      addEventListener('DOMContentLoaded', () => (document.documentElement.style.fontSize = size));
    }, size);
    await tour(page, async (name) => {
      const over = await page.evaluate(() => {
        const wide = [...document.querySelectorAll('body, main, .page, dialog, .controls, .talk')];
        return wide.filter((e) => e.scrollWidth > e.clientWidth + 1).map((e) => e.className);
      });
      expect(over, name).toEqual([]);
      const across = await page.evaluate(() => document.documentElement.scrollWidth);
      expect(across, name).toBeLessThanOrEqual(320);
      if (SHOTS) await page.screenshot({ path: `${SHOTS}/${size}-${name}.png` });
    });
  });
}

test('nothing is asked of another host, and nothing breaks the security policy', async ({
  page,
  baseURL,
}) => {
  const own = new URL(baseURL ?? '').host;
  const hosts = new Set<string>();
  const complaints: string[] = [];
  page.context().on('request', (request) => hosts.add(new URL(request.url()).host));
  page.on('console', (message) => {
    if (message.type() === 'error') complaints.push(message.text());
  });
  page.on('pageerror', (error) => complaints.push(error.message));
  await tour(page, () => Promise.resolve());
  expect([...hosts].filter((host) => host && host !== own)).toEqual([]);
  expect(complaints).toEqual([]);
});

test('pieces slide, unless less motion is asked for', async ({ page }) => {
  const moving = async () => {
    await start(page, ALWAYS_ENDS);
    await page.evaluate(() => {
      // eslint-disable-next-line @typescript-eslint/unbound-method
      const animate = Element.prototype.animate;
      Element.prototype.animate = function (...args) {
        document.body.dataset.slid = 'yes';
        return animate.apply(this, args);
      };
    });
    await move(page);
    await expect(status(page)).toHaveText('Player 2 to move');
    return page.evaluate(() => document.body.dataset.slid ?? 'no');
  };
  expect(await moving()).toBe('yes');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.reload();
  expect(await moving()).toBe('no');
});

test('works without a network after the first visit', async ({ page, context }) => {
  await page.goto('./');
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.reload();
  await context.setOffline(true);
  await page.reload();
  await expect(page.locator('.thumbnail[data-painted]').first()).toBeVisible();
  await page.getByRole('searchbox').fill('Clobber');
  await expect(page.locator('.cards .thumbnail[data-painted]').first()).toBeVisible();
  await start(page, ALWAYS_ENDS);
  await expect(status(page)).toHaveText('Player 1 to move');
  await page.reload();
  await expect(status(page)).toHaveText('Player 1 to move');
});

test('the software licences open, also without a network', async ({ page, context }) => {
  await page.goto('./');
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.reload();
  await context.setOffline(true);
  await page.goto('./#/settings');
  const opened = page.waitForEvent('popup');
  await page.getByRole('link', { name: 'Software licences' }).click();
  await expect((await opened).locator('body')).toContainText('# Third-party software');
});

/** Rewrites one file of a copy of the site. */
async function change(file: string, from: RegExp, to: string) {
  const before = await readFile(file, 'utf8');
  expect(before).toMatch(from);
  await writeFile(file, before.replace(from, to));
}

test('a new release takes over once the old one is closed, and games stay', async ({ context }) => {
  const site = await mkdtemp(join(tmpdir(), 'every-board-update-'));
  await cp(DIST, site, { recursive: true });
  const server = serve(0, { root: site });
  await new Promise((listening) => server.once('listening', listening));
  const address = `http://127.0.0.1:${(server.address() as AddressInfo).port}${SUBPATH}`;
  try {
    let page = await context.newPage();
    await page.goto(address);
    await page.evaluate(() => navigator.serviceWorker.ready);
    await start(page, ALWAYS_ENDS, [], address);
    await move(page);
    await expect(status(page)).toHaveText('Player 2 to move');
    const game = page.url();
    const marked = () => page.locator('meta[name=release]');

    await change(
      join(site, 'index.html'),
      /<\/head>/,
      '<meta name="release" content="two"></head>',
    );
    await change(join(site, 'sw.js'), /const VERSION = '/, "const VERSION = 'two-");
    await page.evaluate(async () => (await navigator.serviceWorker.ready).update());
    const waiting = () =>
      page.evaluate(async () => !!(await navigator.serviceWorker.getRegistration())?.waiting);
    await expect.poll(waiting).toBe(true);
    // The open page keeps its own release.
    await page.reload();
    await expect(status(page)).toHaveText('Player 2 to move');
    await expect(marked()).toHaveCount(0);

    await expect(async () => {
      await page.close();
      page = await context.newPage();
      await page.goto(game);
      await expect(marked()).toHaveCount(1, { timeout: 1000 });
    }).toPass();
    await expect(status(page)).toHaveText('Player 2 to move');
    await expect.poll(() => page.evaluate(async () => (await caches.keys()).length)).toBe(1);
  } finally {
    server.close();
    server.closeAllConnections();
    await rm(site, { recursive: true, force: true });
  }
});
