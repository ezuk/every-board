import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

import { fileName, quote, read, sort } from '../src/app/files.ts';
import { letter } from '../src/app/letter.ts';
import { address, parse, type Route } from '../src/app/route.ts';
import { EVERYTHING, find, index } from '../src/app/search.ts';
import { kept, place } from '../src/app/words.ts';
import type { Listing } from '../src/engine/protocol.ts';
import { reportsTo } from '../src/name.ts';

test('every screen has an address that leads back to it', () => {
  const routes: Route[] = [
    { screen: 'library' },
    { screen: 'settings' },
    { screen: 'file' },
    { screen: 'game', id: 'board/war/Chaturanga (Al-Adli) #2?' },
    { screen: 'table', key: 'ab12' },
    { screen: 'table', key: 'ab12', over: 'rules' },
  ];
  for (const route of routes) assert.deepEqual(parse(address(route)), route);
  assert.deepEqual(parse('#/game/%E0'), { screen: 'library' });
  assert.deepEqual(parse('#/nowhere'), { screen: 'library' });
});

const game = (name: string, kind: string, players: number, aliases?: string[]): Listing => ({
  id: name,
  name,
  kind,
  players,
  world: 'iris',
  summary: '',
  ...(aliases && { aliases }),
});

const finds = (games: Listing[]) => {
  const all = index(games);
  return (words: string, more = {}) =>
    find(all, { ...EVERYTHING, words, ...more }).map(({ game }) => game.name);
};

test('search ignores case, accents and punctuation, and looks in all names and kinds', () => {
  const names = finds([
    game('Tic-Tac-Toe', 'Line', 2),
    game('Bagh Chal', 'Hunt', 2, ['Tigers and Goats']),
    game('Pachīsī', 'Race', 4),
    game("Nine Men's Morris", 'Line', 1, ['Merels']),
  ]);
  assert.deepEqual(names('PACHISI'), ['Pachīsī']);
  assert.deepEqual(names('goats tig'), ['Bagh Chal']);
  for (const words of ['tic tac toe', 'tic-t', 'TOE'])
    assert.deepEqual(names(words), ['Tic-Tac-Toe'], words);
  for (const words of ['nine mens', 'nine men’s morris', 'morris nine ', 'ERELS'])
    assert.deepEqual(names(words), ["Nine Men's Morris"], words);
  assert.deepEqual(names('nothing'), []);
  assert.deepEqual(names('', { kind: 'Hunt' }), ['Bagh Chal']);
  assert.deepEqual(names(' - ', { players: 1 }), ["Nine Men's Morris"]);
  assert.deepEqual(names('tac', { kind: 'Race' }), []);
});

test('the closest names come first', () => {
  const names = finds([
    game('Alice Chess', 'War', 2),
    game('Banqi', 'Chess family', 2),
    game('Chess', 'War', 2),
    game('Chessence', 'War', 2),
    game('Dog Chess Go', 'War', 2),
    game('Shatranj', 'War', 2, ['Chess']),
  ]);
  const order = ['Chess', 'Shatranj', 'Chessence', 'Alice Chess', 'Dog Chess Go', 'Banqi'];
  assert.deepEqual(names('chess'), order);
});

test('tells games, definitions and saved games apart', () => {
  const file = (name: string, text = '(game "A")') => ({ name, text });
  assert.equal(sort([file('a.def'), file('b.lud')]).is, 'game');
  assert.equal(sort([file('a.def')]).is, 'definitions');
  assert.equal(sort([file('a.lud'), file('b.lud')]).is, 'problem');
  assert.equal(sort([]).is, 'problem');
  // A report of a problem holds the saved game that it is about.
  const report = new URL('../../fixtures/protocol/report.json', import.meta.url);
  const { result } = JSON.parse(readFileSync(report, 'utf8')) as { result: { text: string } };
  assert.equal(sort([file('report.txt', result.text)]).is, 'save');
  const save = { version: 1, name: 'A', game: { pack: 'a' }, decisions: [] };
  const kind = (value: unknown) => sort([file('a.json', JSON.stringify(value))]).is;
  assert.equal(kind(save), 'save');
  assert.equal(kind({ version: 1 }), 'problem');
  for (const game of [null, 'a', 1, undefined]) assert.equal(kind({ ...save, game }), 'problem');
  assert.equal(kind({ ...save, decisions: {} }), 'problem');
  assert.equal(sort([file('a.json', '{')]).is, 'problem');
});

test('files that are too large or cannot be read are refused', async () => {
  const large = { name: 'a.lud', size: 9e6, text: () => Promise.reject(new Error()) };
  const folder = { ...large, size: 0 };
  for (const file of [large, folder])
    assert.equal((await read([file as unknown as File])).is, 'problem');
});

test('a mistake is shown with its line, or a part of a very long one', () => {
  assert.equal(quote('one\ntwo\r\nthree', 2, 1), 'two');
  assert.equal(quote('one', 7, 1), undefined);
  const long = `${'a'.repeat(1000)}!${'b'.repeat(1000)}`;
  const part = quote(long, 1, 1001) ?? '';
  assert.match(part, /^…a+!b+…$/);
  assert.equal(part.length, 202);
  assert.match(quote(long, 1, 1) ?? '', /^a+…$/);
  assert.match(quote(long, 1, 2001) ?? '', /^…b+$/);
});

test('what is kept says how much of it is finished', () => {
  const words = (...over: boolean[]) => kept(over.map((each) => ({ over: each })));
  assert.equal(words(), '0 saved games');
  assert.equal(words(false), '1 saved game');
  assert.equal(words(true), '1 saved game, finished');
  assert.equal(words(false, true, true), '3 saved games, 2 of them finished');
});

test('players who share a place are said to', () => {
  const words = (...ranks: number[]) => {
    const all = ranks.map((rank) => ({ rank }));
    return ranks.map((rank) => place(rank, all));
  };
  assert.deepEqual(words(1, 2, 3, 4), ['1st', '2nd', '3rd', '4th']);
  assert.deepEqual(words(1.5, 1.5), ['Shared 1st', 'Shared 1st']);
  assert.deepEqual(words(2, 2, 2), ['Shared 1st', 'Shared 1st', 'Shared 1st']);
  assert.deepEqual(words(1, 2.5, 2.5), ['1st', 'Shared 2nd', 'Shared 2nd']);
});

test('a saved game gets a file name that any system takes', () => {
  assert.equal(fileName('A/B: "C"?'), 'A B C.ludsave');
  assert.equal(fileName('///'), 'game.ludsave');
});

test('an email holds a short report, and asks for a long one to be pasted', () => {
  const short = letter('a@b.c', 'Chess & Co', 'It broke\nhere');
  assert.equal(short.link, 'mailto:a@b.c?subject=Chess%20%26%20Co&body=It%20broke%0D%0Ahere');
  assert.ok(short.whole);
  const long = letter('a@b.c', 'Chess', 'x'.repeat(5000));
  assert.ok(!long.whole && long.link.includes('paste') && long.link.length < 300);
});

test('the address for reports is whole, but no file spells it out', () => {
  assert.match(reportsTo(), /^\w+@\w+\.\w+$/);
  const source = readFileSync(new URL('../src/name.ts', import.meta.url), 'utf8');
  for (const part of reportsTo().split(/[@.]/)) assert.ok(!source.includes(part));
});
