/** A sheet of many boards from the pictures of the library, tilted, by day and by night. */
import fs from 'node:fs';
import { open } from './browser.mjs';
const [out, from = 0, step = 27, many = 48] = process.argv.slice(2);
const APPS = `${import.meta.dirname}/../../target/apps`;
const { games } = JSON.parse(fs.readFileSync(`${APPS}/pack.json`));
const pages = new Map();
const picture = (at) => { const n = Math.floor(at / 48); if (!pages.has(n)) pages.set(n, JSON.parse(fs.readFileSync(`${APPS}/pictures/${n}.json`))); return pages.get(n)[at % 48]; };
const numbers = String(from).includes(',') ? String(from).split(',').map((name) => games.findIndex((game) => game.name === name)).filter((at) => at >= 0) : Array.from({ length: many }, (_, i) => (Number(from) + i * step) % games.length);
const ROLE = { label: '#888' };
const svg = (p, night) => {
  const ink = (i) => (i ? (i[0] === '#' ? (night ? p.night[i] ?? i : i) : ROLE[i] ?? 'none') : 'none');
  const one = (s, at) => 'path' in s ? `<path d="${s.path}" fill="${ink(s.fill)}" stroke="${s.stroke ? ink(s.stroke.ink) : 'none'}" stroke-width="${s.stroke?.width ?? 0}" stroke-linecap="round" stroke-linejoin="round"/>${night && p.grained?.includes(at) ? `<path d="${s.path}" fill="url(#grain)"/>` : ''}` : `<text x="${s.at.x}" y="${s.at.y}" font-size="${s.size}" dy=".36em" text-anchor="middle" fill="${ink(s.ink)}" font-family="sans-serif">${s.text}</text>`;
  return `<svg viewBox="0 0 ${p.width} ${p.height}" style="aspect-ratio:${p.width}/${p.height};${p.width > p.height ? 'width:150px' : 'height:150px'}">${p.shapes.map(one).join('')}</svg>`;
};
const SIDE = { coral: '#B9482F', pink: '#A23B6B', brick: '#9C3A3E', steel: '#3B6B82', teal: '#22756E', amber: '#A8621A', lilac: '#634BAB', clay: '#9C4F26', sun: '#94700F', sky: '#2C669F', mint: '#2A7A55', leaf: '#567A25', iris: '#474EA6' };
const GROUND = { coral: ['#FFC2AB', '#F99C83'], pink: ['#F9CFE2', '#F1A9C9'], brick: ['#FAC9C3', '#F0A29C'], steel: ['#CFE2EB', '#A3C4D4'], teal: ['#C6EAE4', '#92D2C9'], amber: ['#FFDF9E', '#F9C25E'], lilac: ['#DDD4FA', '#BBABF0'], clay: ['#F9CFB1', '#F0AA80'], sun: ['#FFE996', '#FFD450'], sky: ['#C9E4FA', '#98C9F1'], mint: ['#C6EEDC', '#92DABA'], leaf: ['#DDEFB9', '#BBDD84'], iris: ['#D3D7FA', '#ABB3F2'] };
const tile = (at, night) => { const p = picture(at); return p ? `<div class="t" style="background:${night ? 'radial-gradient(circle at 50% 35%,#5c2542,#260F20 90%)' : `linear-gradient(160deg,${GROUND[p.world]})`}"><div style="filter:${[1, 2, 4].map((d) => `drop-shadow(0 ${d}px 0 ${night ? '#2d120c' : SIDE[p.world]})`).join(' ')} drop-shadow(0 12px 10px ${night ? '#0008' : SIDE[p.world] + '66'})"><div style="transform:perspective(900px) rotateX(48deg) rotateZ(-28deg)">${svg(p, night)}</div></div><small style="color:${night ? '#eed' : '#222'}">${games[at].name}</small></div>` : ''; };
const html = `<style>body{margin:0;display:grid;grid-template-columns:repeat(12,150px)}.t{height:150px;display:grid;place-items:center;position:relative;overflow:hidden}small{position:absolute;bottom:2px;left:4px;font:10px sans-serif}svg{display:block;overflow:visible}</style><svg width="0" height="0" style="position:absolute"><defs><pattern id="grain" width="300" height="300" patternUnits="userSpaceOnUse">${Array.from({ length: 60 }, (_, i) => `<path d="M0 ${i * 5} q75 ${((i * 7) % 5) - 2} 150 0 t150 0" fill="none" stroke="#1c0a06" stroke-opacity="${0.05 + ((i * 13) % 7) / 50}" stroke-width="${0.6 + ((i * 11) % 5) / 2}"/>`).join('')}</pattern></defs></svg>${numbers.map((at) => tile(at, false)).join('')}${numbers.map((at) => tile(at, true)).join('')}`;
const { browser, page } = await open({ viewport: { width: 1800, height: 1000 } });
await page.setContent(html);
await page.screenshot({ path: out, fullPage: true });
await browser.close();
