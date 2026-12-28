/**
 * Paints the openings of all games in a browser and compares them with what the engine meant. See
 * `docs/TESTING.md`.
 *
 * Usage: node tools/paint.ts [chromium|firefox|webkit] [--break ends|roles|text] [part of a name]...
 * JOBS says how many pages paint at a time.
 */
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { parseArgs } from 'node:util';

import { chromium, firefox, webkit } from '@playwright/test';

import { APPS, FAULTS, judge, paint, type Fault } from './painting.ts';

const BROWSERS = { chromium, firefox, webkit };
const isBrowser = (name: string | undefined): name is keyof typeof BROWSERS =>
  name !== undefined && name in BROWSERS;
const isFault = (name: string): name is Fault => name in FAULTS;

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: { break: { type: 'string' } },
});
const [first, ...rest] = positionals;
const name = isBrowser(first) ? first : 'chromium';
const wanted = isBrowser(first) ? rest : positionals;
const fault = values.break;
if (fault !== undefined && !isFault(fault)) {
  console.error(`Unknown fault "${fault}": ${Object.keys(FAULTS).join(', ')}`);
  process.exit(2);
}

const folder = join(APPS, 'paint-all');
const into = join(APPS, `painted-all-${name}`);
const tool = join(APPS, '../release/ludii');
const written = spawnSync(tool, ['paint', 'write', folder, ...(wanted.length ? wanted : ['all'])], {
  stdio: 'inherit',
  cwd: join(APPS, '../..'),
});
if (written.status !== 0) process.exit(written.status ?? 2);
const browser = await BROWSERS[name].launch();
const began = performance.now();
const jobs = Number(process.env.JOBS ?? 4);
const count = await paint(browser, { folder, into, jobs, ...(fault && { fault }) });
await browser.close();
console.log(
  `${name} painted ${count} images in ${Math.round((performance.now() - began) / 1000)} s`,
);
const { passed, said } = judge(folder, into);
console.log(said.trimEnd());
process.exit(passed ? 0 : 1);
