/**
 * The all-games test with a very small test pack, written for this checkout:
 * `ludii tests target/apps/tests-small line/Tic-Tac-Toe two_rows/Oware escape/Tavli`
 */
import { expect, test } from '@playwright/test';
import { spawn, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { build } from 'vite';

import { keyOf, Report, started } from '../src/testing/report.ts';
import { button, download, PACK, passes, read, serving, state, WEB, write } from './site.ts';

const { cases } = read();
const recordings = cases.length;

const command = (browser: string, report: string, tests: string, ...extra: string[]) =>
  ['tools/games.ts', browser, '--tests', tests, '--report', report, ...extra] as const;

/** Runs the command line tool, and reads what it printed and reported. */
function games(browser: string, report: string, { fault = '', tests = PACK } = {}) {
  const args = command(browser, report, tests, ...(fault ? ['--break', fault] : []));
  const run = spawnSync('node', args, { cwd: WEB, encoding: 'utf8', env: process.env });
  const lines = existsSync(report) ? readFileSync(report, 'utf8').split('\n') : [];
  const found = new Report(lines.slice(1));
  return { status: run.status, out: run.stdout + run.stderr, lines, found, passed: passes(found) };
}

test('the command line passes a whole test pack, and goes on from its report', ({
  browserName,
}, info) => {
  const report = info.outputPath('report.jsonl');
  const first = games(browserName, report);
  expect(first.status, first.out).toBe(0);
  expect(first.passed).toEqual([recordings, recordings, recordings]);
  const again = games(browserName, report);
  expect(again.status, again.out).toBe(0);
  expect(again.lines).toEqual(first.lines);
});

const FAULTS = [
  ['digest', [1, 0, 0]],
  ['touch', [1, 0, 1]],
  ['drawing', [0, 1, 0]],
] as const;

for (const [fault, lost] of FAULTS) {
  test(`a broken ${fault} is noticed`, ({ browserName }, info) => {
    const run = games(browserName, info.outputPath('report.jsonl'), { fault });
    expect(run.status, run.out).toBe(1);
    expect(run.passed).toEqual(lost.map((each) => recordings - each));
  });
}

const short = cases.filter(({ turns }) => turns.length < 20);

test('the command line goes on from a report that was cut off, and from no other', ({
  browserName,
}, info) => {
  const report = info.outputPath('report.jsonl');
  const tests = write(info.outputPath('tests'), short);
  const [header = '', ...lines] = games(browserName, report, { tests }).lines;
  const [first, second] = short;
  if (!first || !second) throw new Error('The test pack is too small');
  const outcomes = lines.filter((line) => line.includes('"match"'));
  const kept = outcomes.filter((line) => !new Report([line]).done.has(keyOf(first)));
  // The first has ended the app twice, and the last line was being written.
  const twice = [started(first, true), started(first, true)];
  writeFileSync(
    report,
    [header, ...twice, ...kept.slice(1), started(second, true).slice(0, 40)].join('\n'),
  );
  const cut = games(browserName, report, { tests });
  expect(cut.status, cut.out).toBe(1);
  expect(cut.passed).toEqual([1, 1, 1].map((lost) => short.length - lost));
  expect(cut.found.done.get(keyOf(first))?.problem).toContain('ended the app both times');
  expect(cut.found.done.size).toBe(short.length);

  // The same lines of another build say nothing about this one.
  const other = JSON.stringify({ ...(JSON.parse(header) as object), build: 'another' });
  writeFileSync(report, [other, ...outcomes, ''].join('\n'));
  const fresh = games(browserName, report, { tests });
  expect(fresh.status, fresh.out).toBe(0);
  expect(fresh.lines[0]).toBe(header);
  expect(fresh.lines.filter((line) => line.includes('"started":true'))).toHaveLength(short.length);
});

test('the command line refuses a spoiled test pack and a report that is in use', async ({
  browserName,
}, info) => {
  const report = info.outputPath('report.jsonl');
  const tests = write(info.outputPath('tests'), short);
  const file = join(tests, 'tests-000.jsonl');
  const whole = readFileSync(file, 'utf8');
  writeFileSync(file, whole.replace('Tic-Tac-Toe', 'Tic-Tac-Two'));
  const spoiled = games(browserName, report, { tests });
  expect([spoiled.status, spoiled.lines], spoiled.out).toEqual([2, []]);
  expect(spoiled.out).toContain('has been changed');

  const running = spawn('node', command(browserName, report, PACK), { cwd: WEB, stdio: 'ignore' });
  try {
    await expect.poll(() => existsSync(report), { timeout: 60_000 }).toBe(true);
    const second = games(browserName, report);
    expect(second.status, second.out).toBe(2);
    expect(second.out).toContain('Another run is writing');
  } finally {
    running.kill('SIGINT');
    await once(running, 'exit');
  }
});

test('the page stops, goes on after a reload and gives its report', async ({ page, context }) => {
  await serving(PACK, async (address) => {
    await page.goto(address);
    await button(page, 'Start').click();
    await expect(page.locator('main.table')).toBeVisible();
    await button(page, 'Stop').click();
    await expect(state(page)).toHaveAttribute('data-state', 'ready');
    await button(page, 'Go on').click();
    await expect(state(page)).toHaveAttribute('data-state', 'running');
    // A second tab leaves the report alone.
    const other = await context.newPage();
    await other.goto(address);
    await expect(state(other)).toContainText('open in another tab');
    await other.close();
    // Left in the middle, the run goes on by itself.
    await page.bringToFront();
    await page.reload();
    await expect(state(page)).toHaveAttribute('data-state', 'done', { timeout: 300_000 });
    await expect(state(page)).toContainText('Every recording passed, but not every game has run');
    await expect(page.locator('.test-counts')).toContainText(
      `${recordings} of ${recordings} recordings`,
    );
    const report = new Report((await download(page)).slice(1));
    expect(report.done.size).toBe(recordings);
    expect([...report.starts.values()].every((starts) => starts <= 1)).toBe(true);
  });
});

test('a release that uses code of the test cannot be built', async () => {
  const info = test.info();
  const entry = info.outputPath('entry.ts');
  mkdirSync(info.outputDir, { recursive: true });
  const report = JSON.stringify(join(WEB, 'src/testing/report.ts'));
  writeFileSync(entry, `import { TRIES } from ${report};\nconsole.log(TRIES);\n`);
  const release = build({
    configFile: join(WEB, 'vite.config.ts'),
    root: WEB,
    logLevel: 'silent',
    build: { write: false, rolldownOptions: { input: entry } },
  });
  await expect(release).rejects.toThrow('A release may not use');
});

test('the check of a release refuses the test build', () => {
  const run = spawnSync('node', ['tools/release-check.ts', 'dist-test'], {
    cwd: WEB,
    encoding: 'utf8',
  });
  expect(run.status).toBe(1);
  expect(run.stderr).toContain('it has the page of the test');
  expect(run.stderr).toContain('its engine knows the test command "digest"');
  expect(run.stderr).toContain('its engine knows the test command "open"');
});
