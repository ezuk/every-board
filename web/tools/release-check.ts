/**
 * Fails if a release of the site holds anything of the all-games test: its page, its code, or an
 * engine that takes chance results and answers digests.
 * Usage: node tools/release-check.ts [folder]
 */
import { readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

/** Text that only the code of the test holds. */
const MARKS = ['every-board-test', 'gamesTest'];

export async function faultsOf(folder: string): Promise<string[]> {
  const files = readdirSync(folder, { recursive: true, encoding: 'utf8' });
  const faults: string[] = [];
  if (files.includes('test.html')) faults.push('it has the page of the test');
  for (const name of files.filter((each) => /\.(js|html|css)$/.test(each))) {
    const text = readFileSync(join(folder, name), 'utf8');
    const mark = MARKS.find((each) => text.includes(each));
    if (mark) faults.push(`${name} holds code of the test ("${mark}")`);
  }
  const wasm = files.find((each) => each.endsWith('.wasm'));
  const pack = files.find((each) => each.endsWith('pack.json'));
  if (!wasm || !pack) return [...faults, 'it has no engine or no games'];
  // The bindings of the engine that was last built, which is the one in the release.
  const { initSync, Engine } = await import('../engine/ludii.js');
  initSync({ module: readFileSync(join(folder, wasm)) });
  const engine = new Engine(readFileSync(join(folder, pack)));
  const commands = [
    { op: 'digest', session: 1 },
    { op: 'open', game: { pack: '' }, chance: '' },
  ];
  for (const command of commands) {
    const answer = engine.answer(JSON.stringify({ v: 1, request: 1, ...command }));
    const { ok, error } = JSON.parse(answer) as { ok: boolean; error?: { kind: string } };
    if (ok || error?.kind !== 'request') {
      faults.push(`its engine knows the test command "${command.op}"`);
    }
  }
  return faults;
}

if (process.argv[1] === import.meta.filename) {
  // A build with the test is not a release, and goes to another folder.
  if (!process.argv[2] && !['', '0'].includes(process.env.TESTING ?? '')) process.exit(0);
  const folder = resolve(process.argv[2] ?? join(import.meta.dirname, '../dist'));
  const faults = await faultsOf(folder);
  for (const fault of faults) console.error(`Not a release: ${fault}`);
  process.exit(faults.length ? 1 : 0);
}
