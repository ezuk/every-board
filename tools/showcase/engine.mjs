/** The website's engine without the website. It opens the games in saves/ and draws where they stand,
 * the way `ludii draw` draws recorded games. */
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

const ROOT = join(import.meta.dirname, '../..');
/** How wide a board is, and the room between the panels, as in tools/runner/src/draw.rs. */
const [WIDTH, GAP] = [600, 12];
const ROLES = {
  selected: ['#f2b632', 0.75],
  target: ['#1f6feb', 0.75],
  taken: ['#d1242f', 0.75],
  edge: ['#ffffff', 0.84],
  danger: ['#d1242f', 0.75],
  recent: ['#f2b632', 0.4],
  label: ['#44464d', 1],
};

let engine;
async function started() {
  if (engine) return engine;
  const { default: init, Engine } = await import(join(ROOT, 'web/engine/ludii.js'));
  await init({ module_or_path: readFileSync(join(ROOT, 'web/engine/ludii_bg.wasm')) });
  const data = readdirSync(join(ROOT, 'web/dist')).find((name) => name.startsWith('data-'));
  engine = new Engine(readFileSync(join(ROOT, 'web/dist', data, 'pack.json')));
  return engine;
}

async function ask(op, argument) {
  const answer = JSON.parse((await started()).answer(JSON.stringify({ v: 1, request: 1, op, ...argument })));
  if (!answer.ok) throw new Error(`${op}: ${answer.error?.message}`);
  return answer.result;
}

export const saveOf = (key) => join(import.meta.dirname, 'saves', `${key}.json`);

/** What the table shows after the moves of a saved game. */
export async function position(key) {
  const save = JSON.parse(readFileSync(saveOf(key), 'utf8'));
  const { session, view } = await ask('restore', { save });
  const { view: shown } = view.passTo === null ? { view } : await ask('look', { session });
  await ask('close', { session });
  return shown;
}

const paint = (ink) =>
  ROLES[ink] ?? [ink.slice(0, 7), ink.length > 7 ? parseInt(ink.slice(7), 16) / 255 : 1];

function shape(one) {
  if ('path' in one) {
    const [fill, solid] = one.fill ? paint(one.fill) : ['none', 1];
    const line = one.stroke ? stroke(one.stroke) : '';
    return `<path d="${one.path}" fill="${fill}" fill-opacity="${solid}"${line}/>`;
  }
  const { text, at, size, ink, rim, bold } = one;
  const edge = rim ? ` stroke="${paint(rim)[0]}" stroke-width="${size * 0.18}" paint-order="stroke"` : '';
  const said = text.replaceAll('&', '&amp;').replaceAll('<', '&lt;');
  return `<text x="${at.x}" y="${at.y + size * 0.36}" font-size="${size}" font-family="Helvetica" font-weight="${bold ? 'bold' : 'normal'}" text-anchor="middle" fill="${paint(ink)[0]}"${edge}>${said}</text>`;
}

function stroke({ ink, width, dash }) {
  const [colour, solid] = paint(ink);
  const dashes = { dashed: `${width * 3} ${width * 3}`, dotted: `0 ${width * 2.5}` }[dash];
  return ` stroke="${colour}" stroke-opacity="${solid}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round"${dashes ? ` stroke-dasharray="${dashes}"` : ''}`;
}

/** What a view shows as one picture: the hands of the other players side by side above the board, and
 * the own hand and the dice below it. Hands with nothing in them are left out. */
export function picture({ scene: { panels, drawings }, players }) {
  const known = new Map(drawings.map((drawing) => [drawing.name, drawing.shapes]));
  const scale = ({ kind, width, height }) =>
    kind === 'board' ? WIDTH / Math.max(width, height) : Math.min(WIDTH / 100, WIDTH / Math.max(width, 1));
  const others = panels.filter(
    ({ kind, owner, pieces }) => kind === 'hand' && owner > 1 && owner <= players.length && pieces.length,
  );
  const board = panels.filter(({ kind }) => kind === 'board');
  const below = panels.filter(
    (panel) => !others.includes(panel) && (panel.kind === 'dice' || (panel.kind === 'hand' && panel.pieces.length)),
  );
  let [body, y] = ['', GAP];
  for (const row of [others, ...[...board, ...below].map((panel) => [panel])]) {
    if (!row.length) continue;
    const across = row.reduce((sum, panel) => sum + panel.width * scale(panel) + GAP, -GAP);
    let x = GAP + (WIDTH - across) / 2;
    for (const panel of row) {
      body += `<g transform="translate(${x} ${y}) scale(${scale(panel)})">${content(panel, known)}</g>\n`;
      x += panel.width * scale(panel) + GAP;
    }
    y += Math.max(...row.map((panel) => panel.height * scale(panel))) + GAP;
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${WIDTH + 2 * GAP}" height="${y}">${body}</svg>`;
}

/** The empty container, marks, pieces and marks over them. */
function content({ backdrop = [], under, pieces, over }, known) {
  const piece = ({ at, turn = 0, size, drawing }) =>
    `<g transform="translate(${at.x} ${at.y}) rotate(${turn}) scale(${size})">${(known.get(drawing) ?? []).map(shape).join('')}</g>`;
  return [...[...backdrop, ...under].map(shape), ...pieces.map(piece), ...over.map(shape)].join('');
}
