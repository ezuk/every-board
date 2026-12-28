/**
 * The first demonstration of the plan: one build of the site, taken off the network, plays game
 * files that are not part of it, turn by turn as Java played them. `fixtures/traces/own` holds
 * what Java saw. With RECORD=1 the run is written down in `docs/demonstrations/web`.
 */
import { createHash } from 'node:crypto';
import { mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import { expect, test, type Page } from '@playwright/test';

import { begin, middle, openFiles, revision, settled, status, table } from './app.ts';

const root = new URL('../../', import.meta.url);
const RECORD = new URL('docs/demonstrations/web/', root);

/** Each family: a game, the same game with only its aim turned round, and the traces of each. */
const FAMILIES = [
  { game: 'Four Stones', other: 'Four Stones to Avoid', size: 4, seeds: [1, 2] },
  { game: 'Ferry', other: 'Ferry to Avoid', size: 5, seeds: [1, 2, 20] },
];

interface Choice {
  from: number;
  to: number;
}

interface Position {
  kind: 'header' | 'turn' | 'end';
  mover: number;
  legal: Choice[];
  /** Which of the legal moves Java made. */
  index: number;
  winners: number[];
}

interface Trace {
  turns: Position[];
  moves: Choice[];
  result: string;
}

async function trace(name: string): Promise<Trace> {
  const text = await readFile(new URL(`fixtures/traces/own/${name}.jsonl`, root), 'utf8');
  const lines = text.trim().split('\n');
  const positions = lines.map((line) => JSON.parse(line) as Position);
  const turns = positions.filter(({ kind }) => kind === 'turn');
  const [winner] = positions.at(-1)?.winners ?? [];
  return {
    turns,
    moves: turns.map(({ legal, index }) => legal[index] as Choice),
    result: winner ? `Player ${winner} wins` : 'Draw',
  };
}

/** The name of a site of a square board, which its label holds. */
const site = (index: number, size: number) =>
  `${'ABCDE'[index % size]}${Math.floor(index / size) + 1}`;

const open = (page: Page) => page.locator('[role=option][data-use=open]');

/** Checks that exactly these sites can be touched. */
async function offers(page: Page, indices: number[], size: number) {
  const wanted = [...new Set(indices.map((index) => site(index, size)))].sort();
  await expect
    .poll(async () =>
      (await open(page).allTextContents()).map((label) => /[A-E][1-5]/.exec(label)?.[0]).sort(),
    )
    .toEqual(wanted);
}

async function touch(page: Page, index: number, size: number) {
  const before = await revision(page);
  const { x, y } = await middle(open(page).filter({ hasText: site(index, size) }));
  await page.mouse.click(x, y);
  await settled(page, before);
}

/** Passes, as the only thing that can be done. */
async function pass(page: Page) {
  const before = await revision(page);
  await expect(open(page)).toHaveCount(0);
  await page.locator('.choices ul button').filter({ hasText: 'Pass' }).click();
  await settled(page, before);
}

/** Opens a file of the fixtures and plays it as the trace says, comparing every turn. */
async function play(page: Page, game: string, seed: number, size: number) {
  const text = await readFile(new URL(`fixtures/games/${game}.lud`, root), 'utf8');
  const { turns, moves, result } = await trace(`${game} ${seed}`);
  await openFiles(page, { [`${game}.lud`]: text });
  await expect(page.getByRole('heading', { name: game, exact: true })).toBeVisible();
  await begin(page, ['human', 'human']);
  for (const [number, { mover, legal }] of turns.entries()) {
    await expect(status(page)).toHaveText(`Player ${mover} to move`);
    await expect(table(page)).toHaveAttribute('data-decisions', String(number));
    const move = moves[number] as Choice;
    if (move.to < 0) {
      await pass(page);
      continue;
    }
    const moving = move.from !== move.to;
    await offers(
      page,
      legal.map((each) => (moving ? each.from : each.to)),
      size,
    );
    if (moving) {
      await touch(page, move.from, size);
      const reach = legal.filter((each) => each.from === move.from);
      await offers(
        page,
        reach.map((each) => each.to),
        size,
      );
    }
    await touch(page, move.to, size);
  }
  await expect(status(page)).toHaveText(result);
  await expect(open(page)).toHaveCount(0);
  return result;
}

const sha256 = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex');

/** The files of the build that was played, apart from the pictures of the library. */
async function build() {
  const dist = new URL('web/dist/', root);
  const names = await readdir(dist, { recursive: true, withFileTypes: true });
  const files = names
    .filter((entry) => entry.isFile() && !entry.parentPath.endsWith('pictures'))
    .map((entry) => `${entry.parentPath}/${entry.name}`)
    .sort();
  return Promise.all(
    files.map(async (file) => ({
      file: file.slice(dist.pathname.length).replace(/^\//, ''),
      sha256: sha256(await readFile(file)),
    })),
  );
}

test('new files play offline as Java plays them', async ({ page, context, browser }, info) => {
  test.slow();
  await page.goto('./');
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.reload();
  await expect(page.getByRole('button', { name: 'Try a game' })).toBeEnabled();
  await context.setOffline(true);
  await page.reload();

  const played: { game: string; trace: number; result: string }[] = [];
  for (const { game, other, size, seeds } of FAMILIES) {
    // The same moves end the other way round when only the aim is changed.
    const [first, turned] = await Promise.all([trace(`${game} 1`), trace(`${other} 1`)]);
    expect(turned.moves).toEqual(first.moves);
    expect(turned.result).not.toBe(first.result);
    for (const seed of seeds) {
      for (const name of seed === 1 ? [game, other] : [game]) {
        played.push({ game: name, trace: seed, result: await play(page, name, seed, size) });
        if (process.env['RECORD'] && name === 'Ferry' && seed === 1) {
          await mkdir(RECORD, { recursive: true });
          const picture = new URL(`${info.project.name}.png`, RECORD);
          await page.screenshot({ path: picture.pathname });
        }
        await page.getByRole('button', { name: 'Back to the library' }).click();
      }
    }
    expect(played.some(({ result }) => result === 'Draw')).toBe(true);
  }

  if (process.env['RECORD']) {
    const record = {
      date: new Date().toISOString().slice(0, 10),
      browser: info.project.name,
      version: browser.version(),
      system: `${process.platform} ${process.arch}`,
      network: 'off after the first visit',
      played,
      build: await build(),
    };
    const file = new URL(`${info.project.name}.json`, RECORD);
    await writeFile(file, `${JSON.stringify(record, null, 1)}\n`);
  }
});
