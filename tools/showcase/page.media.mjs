/** Makes the pictures of the showcase page: boards cut out along their own shape, positions drawn by
 * the engine, the opening table, the wall of all games and web-sized copies of the screenshots. */
import { execFile } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { cpus } from 'node:os';
import { basename, isAbsolute, join } from 'node:path';
import { promisify } from 'node:util';
import { picture, position, saveOf } from './engine.mjs';
import { OPENING_TABLE, SHOWN_WHOLE } from './page.words.mjs';

const run = promisify(execFile);
export const HERE = import.meta.dirname;
export const ROOT = join(HERE, '../..');
export const SHOWCASE = join(ROOT, 'target/showcase');
export const MEDIA = join(SHOWCASE, 'page');
const LUDII = process.env.LUDII ?? '/Users/ezuk/Documents/GitHub/Ludii';
mkdirSync(MEDIA, { recursive: true });

/** The ground on which both apps lay a board. */
export const GROUND = '#e3e9e0';
/** The sizes of the pictures on the wall and of its sheets. */
export const WALL = { tile: 160, across: 12, side: 36 };

const PAPER = '<rect width="100%" height="100%" fill="#f4f4f1"/>';
/** A mark that shows where a piece can go, with the white ring below it. */
const MARK = /(<path [^>]*stroke="#ffffff" stroke-opacity="0\.84[^>]*\/>)?<path [^>]*#1f6feb" (?:fill|stroke)-opacity="0\.75"[^>]*\/>/g;

/** A drawing of `ludii draw` without its sheet of paper and without the marks for possible moves. */
export const bare = (svg) => svg.replace(PAPER, '').replace(MARK, '');

/** The first panel alone: the board without hands and dice. */
const boardOnly = (svg) => `${svg.split('</g>\n', 1)[0]}</g>\n</svg>`;

export const newerThan = (file, ...sources) =>
  existsSync(file) &&
  sources.every((source) => statSync(source).mtimeMs <= statSync(file).mtimeMs);

export const webp = async (from, to, ...how) => {
  await run('cwebp', ['-quiet', '-m', '6', '-sharp_yuv', '-q', '86', ...how, from, '-o', to]);
  return to;
};

/** Does work on a list, a few at a time. */
export async function each(list, work, most = Math.min(4, cpus().length)) {
  const results = [];
  let next = 0;
  const lane = async () => {
    while (next < list.length) {
      const at = next++;
      results[at] = await work(list[at], at);
    }
  };
  await Promise.all(Array.from({ length: most }, lane));
  return results;
}

/** A browser page that turns SVG text into PNG files. */
export async function painter(browser) {
  const page = await browser.newPage();
  await page.setContent('<!doctype html><title>Painter</title>');
  await page.evaluate(() => {
    const load = async (svg) => {
      const image = new Image();
      image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
      await image.decode();
      return image;
    };
    const canvas = (width, height) => {
      const made = document.createElement('canvas');
      Object.assign(made, { width: Math.round(width), height: Math.round(height) });
      return [made, made.getContext('2d', { willReadFrequently: true })];
    };
    /** The box around everything that is drawn, in units of the picture. */
    const bounds = (image) => {
      const { width, height } = image;
      const [, pen] = canvas(width, height);
      pen.drawImage(image, 0, 0);
      const { data } = pen.getImageData(0, 0, Math.round(width), Math.round(height));
      const across = Math.round(width);
      let [left, top, right, bottom] = [across, Math.round(height), -1, -1];
      for (let at = 3; at < data.length; at += 4) {
        if (data[at] < 12) continue;
        const x = ((at - 3) / 4) % across;
        const y = Math.floor((at - 3) / 4 / across);
        left = Math.min(left, x);
        right = Math.max(right, x);
        top = Math.min(top, y);
        bottom = Math.max(bottom, y);
      }
      if (right < 0) return null;
      const pad = 1;
      return { x: left - pad, y: top - pad, w: right - left + 1 + 2 * pad, h: bottom - top + 1 + 2 * pad };
    };
    const place = (pen, image, box, scale, x, y) => {
      pen.save();
      pen.beginPath();
      pen.rect(x, y, box.w * scale, box.h * scale);
      pen.clip();
      pen.drawImage(image, x - box.x * scale, y - box.y * scale, image.width * scale, image.height * scale);
      pen.restore();
    };
    window.cut = async (svg, size, ground) => {
      const image = await load(svg);
      const box = bounds(image);
      const scale = size / Math.max(box.w, box.h);
      const [made, pen] = canvas(box.w * scale, box.h * scale);
      if (ground) {
        pen.fillStyle = ground;
        pen.fillRect(0, 0, made.width, made.height);
      }
      place(pen, image, box, scale, 0, 0);
      // The shape as a grid of filled and empty cells, for laying boards side by side.
      const cells = 96 / Math.max(box.w, box.h);
      const [small, brush] = canvas(box.w * cells, box.h * cells);
      place(brush, image, box, cells, 0, 0);
      const { data } = brush.getImageData(0, 0, small.width, small.height);
      let shape = '';
      for (let at = 3; at < data.length; at += 4) shape += data[at] > 40 ? '1' : '0';
      return {
        png: made.toDataURL('image/png').split(',')[1],
        width: made.width,
        height: made.height,
        shape: { across: small.width, down: small.height, cells: shape },
      };
    };
    window.sheet = async (svgs, across, tile) => {
      const inner = tile - 8;
      const [made, pen] = canvas(across * tile, Math.ceil(svgs.length / across) * tile);
      for (const [at, svg] of svgs.entries()) {
        const image = await load(svg);
        const box = bounds(image);
        if (!box) continue;
        const scale = inner / Math.max(box.w, box.h);
        const x = (at % across) * tile + (tile - box.w * scale) / 2;
        const y = Math.floor(at / across) * tile + (tile - box.h * scale) / 2;
        place(pen, image, box, scale, x, y);
      }
      return made.toDataURL('image/png').split(',')[1];
    };
  });
  return {
    cut: (svg, size, ground) => page.evaluate(([s, z, g]) => cut(s, z, g), [svg, size, ground]),
    sheet: (svgs, across, tile) =>
      page.evaluate(([s, a, t]) => sheet(s, a, t), [svgs, across, tile]),
    close: () => page.close(),
  };
}

const listed = () => JSON.parse(readFileSync(join(SHOWCASE, 'openings/list.json'), 'utf8'));
const openingFile = (game) => join(SHOWCASE, 'openings/svg', `${game.replaceAll('/', '.')}.svg`);

/** How a game starts, as SVG text without paper and marks. */
export function opening(game) {
  const svg = bare(readFileSync(openingFile(game), 'utf8'));
  return SHOWN_WHOLE.includes(game) ? svg : boardOnly(svg);
}

/** What a game's own file says about where, when and by whom. */
export function facts(game) {
  const text = readFileSync(join(LUDII, 'Common/res/lud', `${game}.lud`), 'utf8');
  const about = text.slice(Math.max(0, text.indexOf('(metadata')));
  const read = (key) =>
    about.match(new RegExp(`\\(${key}\\s+"((?:[^"\\\\]|\\\\.)*)"`))?.[1].replace(/\s+/g, ' ').trim();
  const year = (text) => text?.replace(/(\d+)BCE/g, '$1 BCE');
  const origin = read('origin');
  const old = origin?.match(/^This game was played in (.*?), (from )?around (.*?)\.?$/);
  const made = origin?.match(/^This game is from (.*?)\.?, on (.*?)\.?$/);
  // The first day of 1970 stands for a date that nobody has filled in.
  const date = (made?.[2] ?? read('date'))?.replace('01-01-1970', '').match(/\d{4}$/)?.[0];
  const author = read('author');
  const place = (old ?? made)?.[1].replace(/\.$/, '');
  const known = place && place !== 'Unknown' ? place : undefined;
  const parts = old
    ? [known, `${old[2] ?? ''}around ${year(old[3])}`]
    : [author && !author.startsWith('<') ? author : undefined, known, date];
  return parts.filter(Boolean).join(', ');
}

const KINDS = [
  ['board/hunt', 'Hunt'],
  ['board/race', 'Race'],
  ['board/sow', 'Sowing'],
  ['board/space/line', 'Line'],
  ['board/space/connection', 'Connection'],
  ['board/space/territory', 'Territory'],
  ['board/space', 'Space'],
  ['board/war/custodial', 'War, capture by surrounding'],
  ['board/war/leaping', 'War, capture by leaping'],
  ['board/war/replacement/checkmate/shogi', 'Shogi family'],
  ['board/war/replacement/checkmate/xiangqi', 'Xiangqi family'],
  ['board/war/replacement/checkmate', 'Chess family'],
  ['board/war', 'War'],
  ['dominoes', 'Dominoes'],
  ['experimental', 'Experimental'],
  ['math', 'Mathematics'],
  ['puzzle/deduction', 'Puzzle, deduction'],
  ['puzzle', 'Puzzle, planning'],
  ['simulation', 'Simulation'],
];
const kind = (game) => KINDS.find(([start]) => game.startsWith(`${start}/`))?.[1] ?? '';

/** All games on sheets of small pictures, with what the wall says about each. */
export async function wall(paint) {
  const list = listed();
  if (list.length !== WALL.side ** 2) throw new Error(`${list.length} games do not fill the wall`);
  const games = list.map(({ name, game }) => ({ name, kind: kind(game), facts: facts(game) }));
  const perSheet = WALL.across ** 2;
  const sheets = [];
  for (let from = 0; from < list.length; from += perSheet) {
    const name = join(MEDIA, `wall-${from / perSheet}`);
    if (!existsSync(`${name}.webp`)) {
      const svgs = list.slice(from, from + perSheet).map(({ game }) => opening(game));
      const png = await paint().then((painter) => painter.sheet(svgs, WALL.across, WALL.tile));
      writeFileSync(`${name}.png`, Buffer.from(png, 'base64'));
      await webp(`${name}.png`, `${name}.webp`, '-q', '80', '-alpha_q', '85');
      console.log(`${name}.webp`);
    }
    sheets.push(`${name}.webp`);
  }
  return { games, sheets };
}

/** Numbers that are the same in every run. */
function chance(seed) {
  let state = seed;
  return () => (state = (state * 48271) % 2147483647) / 2147483647;
}

/** The cells that a board of some size covers, with a gap around them, and the ring around those. */
function footprint({ across, down, cells }, size, gap) {
  const scale = size / Math.max(across, down);
  const [w, h] = [Math.max(1, Math.round(across * scale)), Math.max(1, Math.round(down * scale))];
  const pad = gap + 2;
  const [aw, ah] = [w + 2 * pad, h + 2 * pad];
  let grid = new Uint8Array(aw * ah);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const from = Math.min(down - 1, Math.floor(y / scale)) * across + Math.min(across - 1, Math.floor(x / scale));
      if (cells[from] === '1') grid[(y + pad) * aw + x + pad] = 1;
    }
  }
  const body = grid.slice();
  const grow = (old) => {
    const next = old.slice();
    for (let y = 1; y < ah - 1; y++) {
      for (let x = 1; x < aw - 1; x++) {
        const at = y * aw + x;
        if (!old[at] && (old[at - 1] || old[at + 1] || old[at - aw] || old[at + aw])) next[at] = 1;
      }
    }
    return next;
  };
  for (let i = 0; i < gap; i++) grid = grow(grid);
  const ring = grow(grid);
  const points = (test) => {
    const found = [];
    for (let at = 0; at < aw * ah; at++) if (test(at)) found.push([(at % aw) - pad, Math.floor(at / aw) - pad]);
    return found;
  };
  return { w, h, body: points((at) => body[at]), kept: points((at) => grid[at]), ring: points((at) => ring[at] && !grid[at]) };
}

/**
 * Lays boards on a table so that they fit around each other and around the words.
 * Everything is in cells; a board may hang over the edge of the table.
 */
function lay(boards, { width, height, unit, words, sizes, seed, gap }) {
  const [across, down] = [Math.round(width / unit), Math.round(height / unit)];
  const taken = new Uint8Array(across * down);
  for (const [x, y, w, h] of words) {
    for (let row = Math.floor(y / unit); row < (y + h) / unit; row++) {
      for (let col = Math.floor(x / unit); col < (x + w) / unit; col++) taken[row * across + col] = 1;
    }
  }
  const random = chance(seed);
  const shuffled = (list) => {
    for (let at = list.length - 1; at > 0; at--) {
      const other = Math.floor(random() * (at + 1));
      [list[at], list[other]] = [list[other], list[at]];
    }
    return list;
  };
  const laid = [];
  const queue = boards.map((board) => ({ board, size: sizes[board.size] })).filter(({ size }) => size);
  for (const { board, size } of queue) {
    for (const part of [1, 0.88, 0.76, 0.66]) {
      const spot = fit(footprint(board.shape, (size * part) / unit, gap));
      if (!spot) continue;
      const { x, y, print } = spot;
      for (const [dx, dy] of print.body) {
        const [col, row] = [x + dx, y + dy];
        if (col >= 0 && row >= 0 && col < across && row < down) taken[row * across + col] = 1;
      }
      laid.push({ title: board.title, x: x * unit, y: y * unit, w: print.w * unit, h: print.h * unit });
      break;
    }
  }
  return laid;

  function fit(print) {
    const { w, h, ring } = print;
    const kept = shuffled(print.kept);
    let best = null;
    const over = 0.3;
    for (let y = Math.round(-h * over); y < down - h * (1 - over); y += 1) {
      for (let x = Math.round(-w * over); x < across - w * (1 - over); x += 1) {
        const free = kept.every(([dx, dy]) => {
          const [col, row] = [x + dx, y + dy];
          return col < 0 || row < 0 || col >= across || row >= down || !taken[row * across + col];
        });
        if (!free) continue;
        let touching = 0;
        for (const [dx, dy] of ring) {
          const [col, row] = [x + dx, y + dy];
          if (col < 0 || row < 0 || col >= across || row >= down) touching += 0.55;
          else if (taken[row * across + col]) touching += 1;
        }
        const score = touching / ring.length + random() * 0.03;
        if (!best || score > best.score) best = { x, y, score, print };
      }
    }
    return best;
  }
}

/** The boards of the opening picture, cut out and laid out for screens and for paper. */
export async function table(paint, layouts) {
  const boards = [];
  const paths = new Map(listed().map(({ name, game }) => [name, game]));
  for (const [title, size] of OPENING_TABLE) {
    const game = paths.get(title);
    const name = join(MEDIA, `table-${title.replace(/[^\w]+/g, '-').toLowerCase()}`);
    if (!existsSync(`${name}.json`)) {
      const pixels = { xl: 640, l: 520, m: 400, s: 280, xs: 180 }[size];
      const { png, ...rest } = await paint().then((painter) => painter.cut(opening(game), pixels));
      writeFileSync(`${name}.png`, Buffer.from(png, 'base64'));
      await webp(`${name}.png`, `${name}.webp`, '-q', '84', '-alpha_q', '90');
      writeFileSync(`${name}.json`, JSON.stringify(rest));
    }
    boards.push({ title, size, file: `${name}.webp`, ...JSON.parse(readFileSync(`${name}.json`, 'utf8')) });
  }
  const file = join(MEDIA, 'table.json');
  const key = JSON.stringify([OPENING_TABLE, layouts]);
  const old = existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : {};
  if (old.key !== key) {
    old.key = key;
    old.laid = Object.fromEntries(Object.entries(layouts).map(([name, how]) => [name, lay(boards, how)]));
    writeFileSync(file, JSON.stringify(old));
  }
  return { boards, laid: old.laid };
}

/** A position from one of Ludii's recorded games, drawn by the engine on the ground of the apps. */
export async function recorded(paint, { game, recording = 1, turn, board = false, size = 1600 }) {
  const short = game.split('/').at(-1).replace(/[^\w]+/g, '-').toLowerCase();
  const name = join(MEDIA, `recorded-${short}-${turn}${board ? '-board' : ''}-${size}`);
  if (!existsSync(`${name}.webp`)) {
    await run(join(ROOT, 'target/release/ludii'), ['draw', game, String(recording), String(turn), `${name}.svg`], {
      cwd: ROOT,
      env: { ...process.env, LUDII },
    });
    const svg = bare(readFileSync(`${name}.svg`, 'utf8'));
    const { png } = await paint().then((painter) => painter.cut(board ? boardOnly(svg) : svg, size, GROUND));
    writeFileSync(`${name}.png`, Buffer.from(png, 'base64'));
    await webp(`${name}.png`, `${name}.webp`);
  }
  return `${name}.webp`;
}

/** Where a game in saves/ stands, drawn by the engine on the ground of the apps. */
export async function played(paint, { played: key, size = 1600, quality = 86 }) {
  const name = join(MEDIA, `played-${key}-${size}`);
  if (!newerThan(`${name}.webp`, saveOf(key), join(HERE, 'engine.mjs'))) {
    const svg = bare(picture(await position(key)));
    const { png } = await paint().then((painter) => painter.cut(svg, size, GROUND));
    writeFileSync(`${name}.png`, Buffer.from(png, 'base64'));
    await webp(`${name}.png`, `${name}.webp`, '-q', String(quality));
  }
  return `${name}.webp`;
}

const plain = (from) => from.replace(/\.png$/, '').replaceAll('/', '-');

/** A copy of a picture, made smaller. */
export async function copy(from, width, quality = 84) {
  const source = isAbsolute(from) ? from : join(SHOWCASE, from);
  const to = join(MEDIA, `${isAbsolute(from) ? basename(from, '.png') : plain(from)}-${width}.webp`);
  if (!newerThan(to, source)) await webp(source, to, '-q', String(quality), '-resize', String(width), '0');
  return to;
}

/** A part of a picture in its full size. */
export async function crop(from, { x, y, w, h }) {
  const [source, to] = [from.replace('.webp', '.png'), from.replace('.webp', '-crop.webp')];
  if (!newerThan(to, source)) {
    await run('magick', [source, '-crop', `${w}x${h}+${x}+${y}`, '+repage', to.replace('.webp', '.png')]);
    await webp(to.replace('.webp', '.png'), to);
  }
  return to;
}

const jpeg = async (from, to, ...how) => {
  if (!newerThan(to, from)) {
    await run('magick', [from, '-strip', ...how, '-sampling-factor', '4:4:4', '-quality', '90', to]);
  }
  return to;
};

/** A copy for paper. A PDF keeps a JPEG as it is, but would unpack a WebP. */
export const print = (from, width) => {
  const source = isAbsolute(from) ? from : join(SHOWCASE, from);
  const name = isAbsolute(from) ? basename(from, '.png') : plain(from);
  return jpeg(source, join(MEDIA, `${name}-${width}-paper.jpg`), '-resize', `${width}x>`);
};

/** A sheet of the wall on the dark ground, for paper. */
export const flat = (from) =>
  jpeg(from, from.replace('.png', '-paper.jpg'), '-background', '#14231c', '-flatten', '-resize', '1500x');

/** The opening table as one picture, for paper. */
export async function cover({ boards, laid }, { width, height }) {
  const to = join(MEDIA, 'cover-paper.jpg');
  if (newerThan(to, join(MEDIA, 'table.json'))) return to;
  const scale = 2.2;
  const layers = laid.paper.flatMap(({ title, x, y, w, h }) => {
    const { file } = boards.find((board) => board.title === title);
    const place = [x, y].map((at) => `${at < 0 ? '-' : '+'}${Math.abs(Math.round(at * scale))}`).join('');
    return ['(', file.replace('.webp', '.png'), '-resize', `${Math.round(w * scale)}x${Math.round(h * scale)}!`, ')', '-geometry', place, '-composite'];
  });
  await run('magick', ['-size', `${width * scale}x${height * scale}`, 'xc:#14231c', ...layers, '-sampling-factor', '4:4:4', '-quality', '90', to]);
  return to;
}

/** The width and height of a WebP file. */
export async function sizeOf(file) {
  const { stdout } = await run('magick', ['identify', '-format', '%w %h', file]);
  const [width, height] = stdout.split(' ').map(Number);
  return { width, height };
}
