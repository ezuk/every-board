/** Reads every example that Rust writes with the app's own descriptions. */
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import test from 'node:test';

import { reply, results } from '../src/engine/protocol.ts';

const FIXTURES = join(import.meta.dirname, '../../fixtures/protocol');

const read = (name: string) =>
  JSON.parse(readFileSync(join(FIXTURES, name), 'utf8')) as {
    result?: { is: keyof typeof results };
  };

for (const name of readdirSync(FIXTURES)) {
  test(`reads ${name}`, () => {
    const answer = read(name);
    const kind = answer.result?.is;
    reply<unknown>(results[kind ?? 'done']).read(answer, name);
  });
}

test('refuses a field that it does not know', () => {
  const answer = { ...read('hello.json'), extra: 1 };
  assert.throws(() => reply(results.hello).read(answer, 'hello'), /no such field/);
});

test('refuses a missing field', () => {
  assert.throws(() => results.done.read({}, 'done'), /done\.is/);
});
