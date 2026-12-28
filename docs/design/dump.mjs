/** Plays some moves of each game on the website and keeps the picture of its board. */
import { open, path, settled, step, rng } from './browser.mjs';
import fs from 'node:fs';
const D = import.meta.dirname;
const SITE = 'http://127.0.0.1:5200/every/board/';
fs.mkdirSync(`${D}/out/svg`, { recursive: true });
const G = JSON.parse(fs.readFileSync(`${D}/games.json`));
const only = process.argv.slice(2);
const { browser, context } = await open({ viewport: { width: 1280, height: 1000 } });
const todo = Object.entries(G).filter(([k]) => !only.length || only.includes(k));
async function one([key, g]) {
  const page = await context.newPage(); page.setDefaultTimeout(9000);
  try {
    await page.goto(SITE + path(g.id));
    await page.waitForFunction(() => { const b = document.querySelector('.play button'); return b && !b.disabled; });
    const text = await page.evaluate(() => document.querySelector('main')?.innerText.slice(0, 1500));
    for (const s of await page.locator('select').all()) await s.selectOption({ label: 'Person' }, { timeout: 300 }).catch(() => {});
    await page.getByRole('button', { name: 'Play', exact: true }).click(); await page.waitForSelector('.table, .pass'); await settled(page);
    const grab = async (name) => { const svg = await page.locator('svg[data-panel="0"]').evaluate((e) => e.outerHTML); fs.writeFileSync(`${D}/out/svg/${name}.svg`, svg); return svg.length; };
    const a = await grab(key);
    const labels = async () => page.locator('[role=option]').evaluateAll((l) => l.map((e) => e.getAttribute('aria-label') || e.textContent));
    if (process.env.LABELS) console.log(key, (await labels()).slice(0, 6));
    const tap = async (label) => { await page.locator('[role=option]').filter({ hasText: new RegExp(`(^| )${label}([,: ]|$)`) }).first().dispatchEvent('click'); await page.waitForTimeout(120); await settled(page); };
    if (g.moves) for (const m of g.moves.split(' ')) for (const p of m.split('-')) await tap(p);
    const pick = rng(g.seed ?? 5);
    for (let i = 0; i < (g.random ?? 0); i++) if (!await step(page, pick)) break;
    await settled(page); await page.waitForTimeout(600);
    if (g.random || g.moves) await grab(key + '-mid');
    if (g.pick) { await tap(g.pick); await page.waitForTimeout(400); await grab(key + '-pick'); }
    console.log(key, 'ok', a, JSON.stringify(text.slice(0, 260)));
  } catch (e) { console.log(key, 'FAIL', String(e).slice(0, 300)); }
  await page.close();
}
await Promise.all([0, 1, 2, 3].map(async () => { while (todo.length) await one(todo.shift()); }));
await browser.close();
