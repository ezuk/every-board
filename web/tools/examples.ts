/**
 * Plays examples/web in Chromium, and uses the package in packages/web as another project would:
 * from its archive, in Node and with the type checker. Run by tools/examples.sh.
 * Usage: node tools/examples.ts
 */
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { tmpdir } from 'node:os';
import { extname, join, resolve } from 'node:path';
import assert from 'node:assert/strict';

import { chromium, type Page } from '@playwright/test';

const ROOT = resolve(import.meta.dirname, '../..');
const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.wasm': 'application/wasm',
};

/** Serves the repository, as the example asks for. */
async function serve() {
  const server = createServer((request, response) => {
    const file = join(ROOT, new URL(request.url ?? '/', 'http://localhost').pathname);
    if (!file.startsWith(ROOT)) return void response.writeHead(404).end();
    readFile(file).then(
      (content) => {
        const type = TYPES[extname(file)] ?? 'application/octet-stream';
        response.writeHead(200, { 'content-type': type }).end(content);
      },
      () => response.writeHead(404).end(),
    );
  });
  await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
  return { server, port: (server.address() as AddressInfo).port };
}

/** Touches the first marked piece, then the first place that it can go to. */
async function move(page: Page) {
  const mark = page.locator('#board path[fill="#1f5f8b88"], #board path[stroke="#1f5f8b88"]');
  await mark.first().click({ force: true });
  await mark.first().click({ force: true });
}

async function playExample() {
  const { server, port } = await serve();
  // A Chrome that is already installed, where Playwright's browser is missing.
  const { CHROME } = process.env;
  const browser = await chromium.launch(CHROME ? { executablePath: CHROME } : {});
  try {
    const page = await browser.newPage();
    const complaints: string[] = [];
    page.on('pageerror', (error) => complaints.push(error.message));
    await page.goto(`http://127.0.0.1:${port}/examples/web/index.html`);
    const status = page.locator('#status');
    await status.filter({ hasText: 'Your move' }).waitFor();
    const before = await page.locator('#board').innerHTML();
    await move(page);
    // The computer has answered once it is the person's turn again with another position.
    await page.waitForFunction(
      (before) =>
        document.querySelector('#board')?.innerHTML !== before &&
        document.querySelector('#status')?.textContent === 'Your move',
      before,
    );
    assert.deepEqual(complaints, []);
    console.log('examples/web: a move and the answer to it were played in Chromium');
  } finally {
    await browser.close();
    server.close();
  }
}

/** A use of the package that has to type check, and two that must not. */
const TYPED = `
import { readFileSync } from 'node:fs';
import { start } from 'ludii-engine';

const wasm = readFileSync(new URL(import.meta.resolve('ludii-engine/engine/ludii_bg.wasm')));
const ask = await start({ wasm });
const hello = ask('hello', {});
const text = '(game "One" (players 2) (equipment { (board (square 3)) (piece "Disc" Each) })'
  + ' (rules (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win)))))';
const file = { name: 'One.lud', text };
const { view } = ask('open', {
  game: { own: { file, definitions: [] } },
  options: [],
  ruleset: null,
  seats: ['human', 'human'],
  seed: '1'.repeat(64),
});
const games: number = hello.games;
console.log(view.status, games);

export function mistakes() {
  // @ts-expect-error A command that there is not.
  ask('dance', {});
  // @ts-expect-error A session is a number.
  ask('close', { session: 'first' });
}
`;

function usePackage() {
  const folder = mkdtempSync(join(tmpdir(), 'ludii-package-'));
  const run = (command: string, args: string[], cwd = folder) =>
    execFileSync(command, args, { cwd, encoding: 'utf8' });
  try {
    const packed = run('npm', ['pack', '--pack-destination', folder], join(ROOT, 'packages/web'));
    writeFileSync(join(folder, 'package.json'), '{ "type": "module", "private": true }');
    writeFileSync(join(folder, 'use.ts'), TYPED);
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', `./${packed.trim()}`]);
    const modules = join(ROOT, 'web/node_modules');
    run(join(modules, '.bin/tsc'), [
      ...['--noEmit', '--strict', '--target', 'es2023', '--module', 'nodenext'],
      ...['--typeRoots', join(modules, '@types'), '--types', 'node', 'use.ts'],
    ]);
    const said = run('node', ['use.ts']);
    assert.equal(said, 'Player 1 to move 0\n');
    console.log('packages/web: installed from its archive, type checked and run');
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

await playExample();
usePackage();
