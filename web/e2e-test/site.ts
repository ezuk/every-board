/** Running the all-games test in a browser, on test packs that are made for one test. */
import { expect, type Page } from '@playwright/test';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import type { AddressInfo } from 'node:net';
import { join, resolve } from 'node:path';

import { digest, type Case, type Index } from '../src/testing/pack.ts';
import { Report, TESTS } from '../src/testing/report.ts';
import { serve, SUBPATH, TEST_ROOT } from '../tools/serve.ts';

export const WEB = resolve(import.meta.dirname, '..');
/** The very small test pack that `ludii tests` has written. */
export const PACK = process.env.TESTS ?? join(WEB, '../target/apps/tests-small');

/** The index of the test pack and its recordings. */
export function read(folder = PACK): { index: Index; cases: Case[] } {
  const index = JSON.parse(readFileSync(join(folder, 'index.json'), 'utf8')) as Index;
  const lines = index.files.flatMap(({ name }) =>
    readFileSync(join(folder, name), 'utf8').trimEnd().split('\n'),
  );
  return { index, cases: lines.map((line) => JSON.parse(line) as Case) };
}

/** Writes a test pack with only these recordings. */
export function write(folder: string, cases: Case[]): string {
  const name = 'tests-000.jsonl';
  const text = Buffer.from(cases.map((each) => `${JSON.stringify(each)}\n`).join(''));
  const files = [{ name, digest: digest(text), recordings: cases.length }];
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, name), text);
  const index = { ...read().index, recordings: cases.length, files };
  writeFileSync(join(folder, 'index.json'), JSON.stringify(index));
  return folder;
}

/** How many recordings of a report have passed `match`, `display` and `touch`. */
export const passes = (report: Report) =>
  TESTS.map((test) => [...report.done.values()].filter((outcome) => outcome[test]).length);

/** Serves the test build with a test pack while `use` runs. */
export async function serving(tests: string, use: (address: string) => Promise<void>) {
  const server = serve(0, { root: TEST_ROOT, tests });
  await new Promise((listening) => server.once('listening', listening));
  const { port } = server.address() as AddressInfo;
  try {
    await use(`http://127.0.0.1:${port}${SUBPATH}test.html`);
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

export const state = (page: Page) => page.locator('[data-state]');
export const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });

/** The report as the page gives it. */
export async function download(page: Page): Promise<string[]> {
  const file = page.waitForEvent('download');
  await button(page, 'Download report').click();
  return readFileSync(await (await file).path(), 'utf8').split('\n');
}

/** Runs a test pack on the page until its end. */
export async function run(page: Page, tests: string): Promise<Report> {
  let report = new Report();
  await serving(tests, async (address) => {
    await page.goto(address);
    await button(page, 'Start').click();
    await expect(state(page)).toHaveAttribute('data-state', 'done', { timeout: 300_000 });
    report = new Report((await download(page)).slice(1));
  });
  return report;
}
