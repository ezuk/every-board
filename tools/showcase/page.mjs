/**
 * Builds the showcase: one HTML file with everything inside it, and a PDF with a layout of its own.
 *
 *   node tools/showcase/page.mjs [folder for the finished files]
 *
 * Needs the saved games and screens of web.mjs, the output of iphone-all.sh, openings.py and replays.py
 * in target/showcase, and cwebp and ImageMagick. What it makes of them is kept in target/showcase/page: delete that folder
 * after taking new pictures. The words are in page.words.mjs, the looks in page.css and page.print.css.
 */
import { copyFileSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { LAYOUTS } from './page.layouts.mjs';
import * as media from './page.media.mjs';
import { paper } from './page.paper.mjs';
import { document } from './page.screen.mjs';
import * as words from './page.words.mjs';

const OUT = resolve(process.argv[2] ?? media.SHOWCASE);
const { chromium } = await import(join(media.ROOT, 'web/node_modules/playwright/index.mjs'));
mkdirSync(OUT, { recursive: true });

const browser = await chromium.launch();
let painter;
const paint = async () => (painter ??= await media.painter(browser));

/** Every picture of the walk in reading order, also those that stand in a feature. */
const shown = words.ROOMS.flatMap(({ rows }) => rows.flatMap((row) => row.feature ?? row)).flatMap(
  (item) => item.stack ?? item,
);

const picture = (item) =>
  item.recorded ? media.recorded(paint, item.recorded) : media.played(paint, item);

const parts = {
  table: await media.table(paint, LAYOUTS),
  wall: await media.wall(paint),
  walk: new Map(),
  shots: new Map(),
  replays: words.REPLAYS.games.map(([name, text]) => ({
    name,
    text,
    data: readFileSync(join(media.SHOWCASE, 'replays', `${name}.json`), 'utf8'),
  })),
  own: readFileSync(join(media.HERE, words.OWN.file), 'utf8'),
};
for (const [name, file] of await media.each(shown, async (item) => [item, await picture(item)])) {
  parts.walk.set(name, { file, ...(await media.sizeOf(file)) });
}
const feature = shown.find((item) => item.crop);
parts.crop = await media.crop(await media.played(paint, { ...feature, size: 3150 }), feature.crop);

const shots = [
  ...words.PHONE.stories.flatMap(({ shots }) =>
    shots.map(([name, , wide]) => [`iphone/${name}`, wide ? 1400 : 660]),
  ),
  ...[...words.WEBSITE.shots, ...words.OWN.shots].map(([name]) => [`web/${name}`, name === 'screen-library' ? 2400 : 1700]),
];
for (const [name, file] of await media.each(shots, async ([name, width]) => [name, await media.copy(`${name}.png`, width)])) {
  parts.shots.set(name, { file, ...(await media.sizeOf(file)) });
}

const html = join(OUT, 'every-board-showcase.html');
writeFileSync(html, document(words, LAYOUTS, parts));
console.log(`${html}: ${(statSync(html).size / 1e6).toFixed(1)} MB`);

const printed = join(media.MEDIA, 'paper.html');
writeFileSync(printed, await paper(words, LAYOUTS, parts, media));
const page = await browser.newPage();
await page.goto(pathToFileURL(printed).href);
await page.evaluate(async () => {
  await document.fonts.ready;
  await Promise.all([...document.images].map((image) => image.decode()));
});
const cut = await page.$$eval('.page', (pages) =>
  pages.flatMap((page, at) => (page.scrollHeight > page.clientHeight + 1 || page.scrollWidth > page.clientWidth + 1 ? [at + 1] : [])),
);
if (cut.length) throw new Error(`Something is cut on page ${cut.join(', ')}`);
const pdf = join(media.MEDIA, 'paper.pdf');
await page.pdf({ path: pdf, preferCSSPageSize: true, printBackground: true, tagged: true });
copyFileSync(pdf, join(OUT, 'every-board-showcase.pdf'));
console.log(`${join(OUT, 'every-board-showcase.pdf')}: ${(statSync(pdf).size / 1e6).toFixed(1)} MB`);
await browser.close();
