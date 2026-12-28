/** Parts that the drafts of the four looks share. */
import fs from 'node:fs';
import { open } from './browser.mjs';
const D = `${import.meta.dirname}/out/`;
fs.mkdirSync(D, { recursive: true });
const hex = (r, g, b) => [r, g, b].map((n) => Number(n).toString(16).padStart(2, '0')).join('');
/** A real board with other paint. look(colour, 'f' or 's', whether it is a piece, game) gives the new paint. */
export function board(game, state, look, attrs = '', wood = false) {
  const text = fs.readFileSync(`${D}svg/${game}${state ? '-' + state : ''}.svg`, 'utf8');
  // Marks of play belong on the table only.
  const clean = state === 'pick' ? text : text.replace(/<(path|circle)[^>]*var\(--role[^>]*>(<\/(path|circle)>)?/g, '').replace(/<path[^>]*rgba\((255, 255, 255|27, 28, 31), 0\.843\)[^>]*>(<\/path>)?/g, '');
  const cut = clean.search(/<g[^>]*data-piece/);
  const [head, tail] = cut < 0 ? [clean, ''] : [clean.slice(0, cut), clean.slice(cut)];
  const paint = (part, piece) => part.replace(/(fill|stroke): ?rgb\((\d+), (\d+), (\d+)\)/g,
    (all, p, r, g, b) => `${p}: ${look(hex(r, g, b), p[0], piece, game) ?? `rgb(${r}, ${g}, ${b})`}`);
  let back = paint(head, false);
  if (wood) back = back.replace(/(<rect class="ground"[^>]*>(<\/rect>)?)/, '$1<g filter="url(#wood)">').replace(/(<\/svg>)?$/, '</g>$1');
  return (back + paint(tail, true)).replace('<svg', `<svg class="b b-${game}" ${attrs}`)
    .replace(/stroke: ?rgba\(255, 255, 255, 0\.843\)/g, 'stroke: var(--rim)').replace(/stroke: ?rgba\(27, 28, 31, 0\.843\)/g, 'stroke: none');
}
export const font = (name, file, extra = '') => `@font-face{font-family:'${name}';src:url(data:font/woff2;base64,${fs.readFileSync(`${import.meta.dirname}/node_modules/${file}`).toString('base64')}) format('woff2');${extra}}`;
export const page = (css, defs, body) => `<!doctype html><meta charset="utf-8"><style>*{box-sizing:border-box;margin:0}body{width:max-content}svg{display:block;overflow:visible}.ground{fill:none}svg.b{width:100%;height:auto}svg.b text{font-variant-numeric:tabular-nums}
.row{display:flex;width:max-content;gap:44px;padding:56px;align-items:flex-start}.phone{position:relative;width:390px;height:844px;border-radius:46px;overflow:hidden;flex:none}.wrap{display:flow-root;width:max-content}.desk{position:relative;width:1360px;height:830px;overflow:hidden;border-radius:18px;margin:56px}
.time{position:absolute;top:15px;left:32px;font-weight:600;font-size:15px;z-index:9}.bat{position:absolute;top:18px;right:28px;width:25px;height:12px;border:1.3px solid;border-radius:4px;z-index:9;opacity:.8}.bat:after{content:'';position:absolute;inset:1.6px 5px 1.6px 1.6px;background:currentColor;border-radius:1.5px}
.ico{width:22px;height:22px;fill:none;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round;overflow:visible}
${css}</style><svg width="0" height="0" style="position:absolute"><defs>${defs}</defs></svg>${body}`;
const I = { search: '<circle cx="10" cy="10" r="6.5"/><path d="M15 15l5 5"/>', undo: '<path d="M8 5L4 9l4 4M4 9h10a5.5 5.5 0 010 11h-3"/>', redo: '<path d="M14 5l4 4-4 4M18 9H8a5.5 5.5 0 000 11h3"/>', book: '<path d="M11 6c-2-1.6-4.500-2-8-2v14c3.500 0 6 .4 8 2 2-1.600 4.500-2 8-2V4c-3.500 0-6 .4-8 2zM11 6v14"/>', more: '<g fill="currentColor" stroke="none"><circle cx="4" cy="11" r="1.900"/><circle cx="11" cy="11" r="1.900"/><circle cx="18" cy="11" r="1.900"/></g>', back: '<path d="M14 4l-7 7 7 7"/>', gear: '<path d="M4 7h9M17 7h2M4 15h2M10 15h9"/><circle cx="15" cy="7" r="2"/><circle cx="8" cy="15" r="2"/>', plus: '<path d="M11 4v14M4 11h14"/>', play: '<path d="M7 4.500l11 6.500-11 6.500z" fill="currentColor"/>', arrow: '<path d="M4 11h14M12 5l6 6-6 6"/>', dice: '<rect x="3.500" y="3.500" width="15" height="15" rx="4"/><g fill="currentColor" stroke="none"><circle cx="8" cy="8" r="1.400"/><circle cx="14" cy="14" r="1.400"/><circle cx="11" cy="11" r="1.400"/></g>', two: '<circle cx="8" cy="7.500" r="3.200"/><path d="M2.500 18c0-3.500 2.500-5.500 5.500-5.500s5.500 2 5.500 5.500M14.500 4.600a3.200 3.200 0 010 5.800M16 12.800c2 .7 3.500 2.500 3.500 5.200"/>' };
export const ico = (n, a = '') => `<svg class="ico" viewBox="0 0 22 22" ${a}>${I[n]}</svg>`;
export const phone = (cls, inner) => `<div class="phone ${cls}"><b class="time">9:41</b><i class="bat"></i>${inner}</div>`;
/** Writes the page and photographs its two parts. */
export async function shoot(name, css, defs, phones, desk) {
  const { browser, page: p } = await open({ viewport: { width: 1480, height: 960 }, deviceScaleFactor: Number(process.env.DPR ?? 1) });
  fs.writeFileSync(`${D}${name}.html`, page(css, defs, `<div class="row" id="phones">${phones.join('')}</div><div class="wrap" id="desk">${desk}</div>`));
  await p.goto(`file://${D}${name}.html`); await p.evaluate(() => document.fonts.ready); await p.waitForTimeout(300);
  await p.locator('#phones').screenshot({ path: `${D}${name}-phone.png` });
  await p.locator('#desk').screenshot({ path: `${D}${name}-desktop.png` });
  await browser.close();
}
