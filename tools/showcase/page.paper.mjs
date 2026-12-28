/** Writes the pages for paper: A4, lying down. Every page is a box of its own, so nothing is cut. */
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { WALL } from './page.media.mjs';
import { drawn, escape, FONTS, lines, ownParts } from './page.screen.mjs';

/** The room for words and pictures on a page, in millimetres. */
const SHEET = { width: 297 - 2 * 14, height: 210 - 2 * 13 };
const GAP = 9;

const { replaySvg } = new Function(
  `${readFileSync(join(import.meta.dirname, 'player.js'), 'utf8')}; return { replaySvg };`,
)();

export async function paper(words, layouts, parts, media) {
  const data = (file) => `data:image/${file.endsWith('.png') ? 'png' : 'jpeg'};base64,${readFileSync(file).toString('base64')}`;
  const image = (file, alt, style = '') => `<img src="${data(file)}" alt="${escape(alt)}"${style && ` style="${style}"`}>`;
  const pages = [];
  const page = (kind, body) => pages.push(`<section class="page ${kind}">${body}</section>`);
  const heading = (title, lead) =>
    `<header><h2>${escape(title)}</h2>${lead ? `<p class="lead">${escape(lead)}</p>` : ''}</header>`;

  // The cover is one picture, laid out like the opening table.
  const { width, height } = layouts.paper;
  const cover = await media.cover(parts.table, layouts.paper);
  page(
    'cover',
    `${image(cover, 'A dark table covered with the boards of many games')}<div class="title"><h1>${words.TITLE.split(' ').map((word) => `<span>${word}</span>`).join(' ')}</h1><p>${words.TAGLINE}</p></div>`,
  );

  // The walk. A row is as wide as the page, or as high as the page allows.
  const caption = ({ name, facts, text }) =>
    `<h3>${escape(name)}</h3><p class="when">${escape(facts)}</p><p>${escape(text)}</p>`;
  const ratio = (item) => {
    const { width, height } = parts.walk.get(item);
    return width / height;
  };
  const picture = async (item, wide) => {
    const file = await media.print(parts.walk.get(item).file.replace('.webp', '.png'), Math.round((wide / 25.4) * 210));
    return image(file, `${item.name}. ${item.alt}`);
  };
  /** How wide a game stands on the page: as wide as its picture, but with room for its words. */
  const wide = (item, high) => Math.max(46, high * ratio(item));
  /** How high the words below a picture are. */
  const under = (item, high) => 15 + 5.3 * Math.ceil(item.text.length / (Math.min(118, wide(item, high)) / 2));
  const tall = (row, high) => high + Math.max(...row.map((item) => under(item, high)));
  /** The greatest height at which rows of pictures fit on a page together. */
  const fit = (rows, room) => {
    const across = ({ length }) => SHEET.width - GAP * (length - 1);
    let high = 160;
    const fits = () =>
      rows.every((row) => row.reduce((sum, item) => sum + wide(item, high), 0) <= across(row)) &&
      rows.reduce((sum, row) => sum + tall(row, high), 0) + 8 * (rows.length - 1) <= room;
    while (high > 20 && !fits()) high -= 1;
    return high;
  };
  /** Shares games out over pages in one or two rows, so that the pictures are large and the pages full. */
  const share = (items, first) => {
    const best = [{ cost: 0, pages: [] }];
    for (let end = 1; end <= items.length; end++) {
      for (let from = Math.max(0, end - 8); from < end; from++) {
        const some = items.slice(from, end);
        const room = SHEET.height - (from === 0 ? first : 0);
        const half = Math.ceil(some.length / 2);
        for (const rows of [[some], [some.slice(0, half), some.slice(half)]]) {
          if (rows.some((row) => row.length < 1 || row.length > 4)) continue;
          const high = fit(rows, room);
          const area = some.reduce((sum, item) => sum + high * high * ratio(item), 0) / (SHEET.width * room);
          const cost = best[from].cost + 0.32 + 2 * (1 - area) ** 2 + (high < (rows.length > 1 ? 62 : 74) ? 1 : 0);
          if (!best[end] || cost < best[end].cost) best[end] = { cost, pages: [...best[from].pages, { rows, high }] };
        }
      }
    }
    return best[items.length].pages;
  };
  const line = async (items, high) =>
    `<div class="row">${(
      await Promise.all(
        items.map(async (item) => `<figure style="width:${wide(item, high).toFixed(1)}mm"><div style="height:${high}mm">${await picture(item, high * ratio(item))}</div><figcaption>${caption(item)}</figcaption></figure>`),
      )
    ).join('')}</div>`;

  const { INTRO, REPLAYS, PHONE, WEBSITE, OWN, WALL_WORDS, RIGHT, CREDITS } = words;
  const shot = async (name, alt, pixels, kind = '') =>
    `<div class="${kind}">${image(await media.print(`${name}.png`, pixels), alt)}</div>`;
  page(
    'intro',
    `<div><p class="big">${escape(INTRO.big)}</p>${INTRO.text.map((text) => `<p>${escape(text)}</p>`).join('')}</div>${await shot(...INTRO.shot, 700, 'phone')}`,
  );

  for (const { title, lead, rows } of words.ROOMS) {
    let head = heading(title, lead);
    const spread = async (items) => {
      for (const { rows, high } of share(items, head ? (lead ? 33 : 26) : 0)) {
        page(`walk${head ? '' : ' alone'}`, `${head}${(await Promise.all(rows.map((row) => line(row, high)))).join('')}`);
        head = '';
      }
    };
    let items = [];
    for (const row of rows) {
      if (!row.feature) {
        items.push(...row.flatMap((item) => item.stack ?? item));
        continue;
      }
      await spread(items);
      items = [];
      const item = row.feature;
      page('feature', `<figure>${await picture(item, SHEET.height)}</figure><div>${caption(item)}${image(await media.print(parts.crop.replace('.webp', '.png'), 900), item.crop.alt)}</div>`);
    }
    if (items.length) await spread(items);
  }

  // In place of a game to step through, a row of its positions.
  const strips = parts.replays.map(({ data, text }) => {
    const game = JSON.parse(data);
    const last = game.frames.length - 1;
    const [w, h] = [0, 1].map((at) => Math.ceil(Math.max(...game.frames.map((frame) => Number(frame[at])))));
    const turns = Array.from({ length: 5 }, (_, at) => Math.round((last * at) / 4));
    const shots = turns.map((turn) => {
      const svg = replaySvg(game, turn).replace(/width="[^"]*" height="[^"]*"/, `viewBox="0 0 ${w} ${h}" role="img" aria-label="${escape(`${game.title} at turn ${turn}`)}"`);
      const says = turn === 0 ? 'The start' : turn === last ? `Turn ${turn}. ${game.frames[turn][2]}` : `Turn ${turn}`;
      return `<figure>${svg}<figcaption>${escape(says)}</figcaption></figure>`;
    });
    return { high: (39.6 * h) / w + 6, html: `<div class="strip"><div><h3>${escape(game.title)}</h3><p>${escape(text)}</p></div>${shots.join('')}</div>` };
  });
  let body = heading(REPLAYS.title, REPLAYS.lead);
  let left = SHEET.height - 33;
  for (const { high, html } of strips) {
    if (high > left) {
      page('replays', body);
      body = '';
      left = SHEET.height;
    }
    body += html;
    left -= high + 7;
  }
  page('replays last', body);

  for (const [at, { title, text, shots }] of PHONE.stories.entries()) {
    const screens = await Promise.all(shots.map(([name, alt, wide]) => shot(`iphone/${name}`, alt, wide ? 1200 : 620, wide ? 'phone wide' : 'phone')));
    page(
      `phones${{ 2: ' two', 4: ' many' }[shots.length] ?? ''}${at % 2 ? ' turned' : ''}`,
      `<div class="words">${at ? '' : heading(PHONE.title, PHONE.lead)}<h3>${escape(title)}</h3><p>${escape(text)}</p></div>${screens.join('')}`,
    );
  }

  const screen = async ([name, alt, says], pixels = 1300) =>
    `<figure>${await shot(`web/${name}`, alt, pixels, 'screen')}<figcaption><p>${escape(says)}</p></figcaption></figure>`;
  const [first, ...rest] = WEBSITE.shots;
  page('website first', `${heading(WEBSITE.title, WEBSITE.lead)}${await screen(first, 1900)}`);
  page('website', (await Promise.all(rest.map((shot) => screen(shot)))).join(''));

  page(
    'own',
    `${heading(OWN.title, OWN.lead)}<div class="bench"><div class="file"><p class="name">${OWN.file}</p>${ownParts(parts.own, OWN.parts)
      .map(([code, note]) => `<div class="part">${lines(code)}<p>${escape(note)}</p></div>`)
      .join('')}</div><div>${(await Promise.all(OWN.shots.map((shot) => screen(shot)))).join('')}</div></div>`,
  );

  const per = WALL.across ** 2;
  const sheets = await Promise.all(parts.wall.sheets.map((file) => media.flat(file.replace('.webp', '.png'))));
  page(
    'all',
    `<div>${heading(WALL_WORDS.title, WALL_WORDS.lead)}</div><div class="wall" role="img" aria-label="Small pictures of all 1,296 games as they start">${sheets.map((file) => image(file, '')).join('')}</div>`,
  );
  if (parts.wall.games.length !== per * sheets.length) throw new Error('The wall is not full');

  page(
    'right',
    `<div>${heading(RIGHT.title)}${RIGHT.text.map((text) => `<p>${escape(text)}</p>`).join('')}</div><div><h3>${escape(RIGHT.openTitle)}</h3><ul>${RIGHT.open.map((text) => `<li>${escape(text)}</li>`).join('')}</ul><p class="date">${escape(RIGHT.close)}</p></div>`,
  );
  page('credits', `<h2>${escape(CREDITS.title)}</h2><div>${CREDITS.text.map((text) => `<p>${text}</p>`).join('')}</div><p class="made">${escape(CREDITS.made(drawn(words)))}</p>`);

  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>${words.TITLE}, a showcase</title><style>
${FONTS}
${readFileSync(join(import.meta.dirname, 'page.print.css'), 'utf8')}
.cover { --ratio: ${width / height}; }
</style></head><body>${pages.join('\n')}</body></html>`;
}
