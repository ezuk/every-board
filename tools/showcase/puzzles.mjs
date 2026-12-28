/** The puzzles: solved here, then partly filled in on the site by touch. */
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { add } from './games.mjs';
import * as site from './lib.mjs';

const lud = (path) => readFileSync(join(site.ROOT, 'games/lud/puzzle', path), 'utf8');

/** The text of one item of a puzzle's "Challenge" option. */
function item(text, name) {
  const from = text.indexOf(`(item "${name}"`);
  const to = text.indexOf('(item "', from + 1);
  return text.slice(from, to < 0 ? undefined : to);
}

const letter = (at) => 'ABCDEFGHIJKLMNOP'[at];
const cell = (index, width) => `${letter(index % width)}${Math.floor(index / width) + 1}`;

/** Fills the cells so that no group repeats a value and every sum comes out. */
function fill(cells, groups, fixed = new Map()) {
  const values = new Map(fixed);
  const of = new Map(cells.map((each) => [each, groups.filter((g) => g.cells.includes(each))]));
  const allowed = (at) => {
    let open = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    for (const group of of.get(at)) {
      const used = group.cells.map((each) => values.get(each)).filter(Boolean);
      open = open.filter((v) => !used.includes(v));
      if (group.sum === undefined) continue;
      const left = group.sum - used.reduce((a, b) => a + b, 0);
      const rest = group.cells.length - used.length - 1;
      open = open.filter((v) => {
        const others = [1, 2, 3, 4, 5, 6, 7, 8, 9].filter((o) => o !== v && !used.includes(o));
        const least = others.slice(0, rest).reduce((a, b) => a + b, 0);
        const most = others.slice(others.length - rest || others.length).reduce((a, b) => a + b, 0);
        return rest ? left - v >= least && left - v <= most : v === left;
      });
    }
    return open;
  };
  const solve = () => {
    let best;
    for (const at of cells) {
      if (values.has(at)) continue;
      const open = allowed(at);
      if (!best || open.length < best.open.length) best = { at, open };
    }
    if (!best) return true;
    for (const value of best.open) {
      values.set(best.at, value);
      if (solve()) return true;
      values.delete(best.at);
    }
    return false;
  };
  if (!solve()) throw new Error('No solution');
  return values;
}

/** Most of the empty cells, leaving gaps spread over the board. */
const most = (list) => list.filter((_, at) => (at * 7) % 10 < 6);

async function set(page, name, value) {
  await site.touch(page, site.square(name));
  await site.choose(page, `Set ${name} to ${value}`);
}

function sudoku() {
  const givens = new Map(
    [...item(lud('deduction/Sudoku.lud'), 'Easy').matchAll(/\{(\d+) (\d+)\}/g)].map((m) => [
      Number(m[1]),
      Number(m[2]),
    ]),
  );
  const nine = [...Array(9).keys()];
  const groups = nine.flatMap((n) => [
    { cells: nine.map((k) => n * 9 + k) },
    { cells: nine.map((k) => k * 9 + n) },
    { cells: nine.map((k) => 27 * Math.floor(n / 3) + 3 * (n % 3) + 9 * Math.floor(k / 3) + (k % 3)) },
  ]);
  const solved = fill([...Array(81).keys()], groups, givens);
  const empty = [...Array(81).keys()].filter((at) => !givens.has(at));
  return async (page) => {
    for (const at of most(empty)) await set(page, cell(at, 9), solved.get(at));
  };
}

function kakuro() {
  const groups = [...item(lud('deduction/Kakuro.lud'), 'Hard').matchAll(/\(hint \{([\d ]+)\} (\d+)\)/g)];
  const runs = groups.map((m) => ({ cells: m[1].trim().split(' ').map(Number), sum: Number(m[2]) }));
  const cells = [...new Set(runs.flatMap((r) => r.cells))];
  const solved = fill(cells, runs);
  return async (page) => {
    for (const at of most(cells)) await set(page, cell(at, 12), solved.get(at));
  };
}

function queens() {
  // The row of the queen in each column.
  const rows = [0, 4, 7, 5, 2, 6, 1, 3];
  return async (page) => {
    for (const column of [0, 1, 2, 3, 4, 5]) await set(page, `${letter(column)}${rows[column] + 1}`, 1);
  };
}

/** A knight's path by Warnsdorff's rule: always on to the square with the fewest ways out. */
function tour(steps) {
  const seen = new Set(['0,0']);
  const path = [[0, 0]];
  const ways = ([x, y]) =>
    [[1, 2], [2, 1], [2, -1], [1, -2], [-1, -2], [-2, -1], [-2, 1], [-1, 2]]
      .map(([a, b]) => [x + a, y + b])
      .filter(([a, b]) => a >= 0 && b >= 0 && a < 8 && b < 8 && !seen.has(`${a},${b}`));
  while (path.length <= steps) {
    const next = ways(path.at(-1)).sort((a, b) => ways(a).length - ways(b).length)[0];
    seen.add(`${next}`);
    path.push(next);
  }
  return path.map(([x, y]) => `${letter(x)}${y + 1}`);
}

function knight() {
  const [first, ...rest] = tour(44);
  return async (page) => {
    await site.touch(page, site.square(first));
    let at = first;
    for (const to of rest) {
      await site.touch(page, new RegExp(`knight on ${at}\\b`));
      await site.touch(page, site.square(to));
      at = to;
    }
  };
}

/** The one loop that gives every numbered cell its count of sides. */
function loop(width, height, hints) {
  const across = width + 1;
  const vertex = (x, y) => y * across + x;
  const edges = [];
  for (let y = 0; y <= height; y++)
    for (let x = 0; x < width; x++) edges.push([vertex(x, y), vertex(x + 1, y)]);
  for (let y = 0; y < height; y++)
    for (let x = 0; x <= width; x++) edges.push([vertex(x, y), vertex(x, y + 1)]);
  const find = (a, b) => edges.findIndex(([p, q]) => p === a && q === b);
  const rules = [];
  for (let v = 0; v < across * (height + 1); v++)
    rules.push({ edges: edges.flatMap((e, i) => (e.includes(v) ? [i] : [])), may: [0, 2] });
  for (const [at, count] of hints) {
    const x = at % width;
    const y = Math.floor(at / width);
    const [a, b, c, d] = [vertex(x, y), vertex(x + 1, y), vertex(x, y + 1), vertex(x + 1, y + 1)];
    rules.push({ edges: [find(a, b), find(c, d), find(a, c), find(b, d)], may: [count] });
  }
  const single = (state) => {
    const on = edges.filter((_, i) => state[i] === 1);
    const reached = new Set([on[0]?.[0]]);
    for (let turn = 0; turn < on.length; turn++)
      for (const [a, b] of on) if (reached.has(a) || reached.has(b)) reached.add(a).add(b);
    return on.length > 0 && on.every(([a]) => reached.has(a));
  };
  const solve = (state) => {
    for (let changed = true; changed; ) {
      changed = false;
      for (const rule of rules) {
        const on = rule.edges.filter((i) => state[i] === 1).length;
        const open = rule.edges.filter((i) => state[i] === undefined);
        const fits = rule.may.filter((n) => n >= on && n <= on + open.length);
        if (!fits.length) return null;
        if (!open.length) continue;
        const value = fits.every((n) => n === on) ? 0 : fits.every((n) => n === on + open.length) ? 1 : null;
        if (value === null) continue;
        for (const i of open) state[i] = value;
        changed = true;
      }
    }
    const at = state.indexOf(undefined);
    if (at < 0) return single(state) ? state : null;
    for (const value of [1, 0]) {
      const next = [...state];
      next[at] = value;
      const found = solve(next);
      if (found) return found;
    }
    return null;
  };
  const found = solve(Array(edges.length).fill(undefined));
  if (!found) throw new Error('No loop');
  const name = (v) => `${letter(v % across)}${Math.floor(v / across) + 1}`;
  return edges.flatMap(([a, b], i) => (found[i] ? [`line ${name(a)} to ${name(b)}`] : []));
}

function slitherlink() {
  const text = item(lud('deduction/Slitherlink.lud'), 'Nikoli Example');
  const hints = [...text.matchAll(/\(hint \{(\d+)\} (\d+)\)/g)].map((m) => [Number(m[1]), Number(m[2])]);
  const lines = loop(7, 7, hints);
  return async (page) => {
    for (const line of most(lines)) {
      await site.touch(page, new RegExp(`${line}\\b`));
      await site.choose(page, `Set ${line} to 1`);
    }
  };
}

const puzzle = (file, id, prepare, quality, shows, options) =>
  add(file, id, {
    seats: ['human'],
    people: ['human'],
    script: prepare,
    options,
    quality,
    shows,
  });

puzzle('sudoku', 'puzzle/deduction/Sudoku', sudoku, 'good',
  'Sudoku, the easy challenge, partly filled in by touch with values from a solver', [['Challenge', 'Easy']]);
puzzle('kakuro', 'puzzle/deduction/Kakuro', kakuro, 'good', 'Kakuro, the hard challenge, partly filled in by touch');
puzzle('slitherlink', 'puzzle/deduction/Slitherlink', slitherlink, 'good', 'Slitherlink, most of the loop drawn by touch');
puzzle('n-queens', 'puzzle/deduction/N Queens', queens, 'good', 'Eight queens with six placed, none attacking another');
puzzle('knights-tour', "puzzle/planning/Knight's Tour", knight, 'good', "Knight's Tour after 44 leaps, partly solved");
