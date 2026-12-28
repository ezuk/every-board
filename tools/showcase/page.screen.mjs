/** Writes the page for screens. */
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { WALL } from './page.media.mjs';

const HERE = import.meta.dirname;
const read = (name) => readFileSync(join(HERE, name), 'utf8');
const data = (file, type) => `data:${type};base64,${readFileSync(file).toString('base64')}`;
const font = (name) => data(join(HERE, 'fonts', `${name}.woff2`), 'font/woff2');

export const escape = (text) =>
  text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');

export const FONTS = [
  ['Rubik', 'rubik', '300 900', 'normal', 'U+0-24F, U+2000-206F, U+20AC, U+2122'],
  ['Rubik', 'rubik-ext', '300 900', 'normal', 'U+100-2BA, U+1E00-1E9F, U+1EF2-1EFF'],
  ['Literata', 'literata', '400', 'normal'],
  ['Literata', 'literata-italic', '400', 'italic'],
]
  .map(
    ([family, file, weight, style, range]) => `@font-face {
  font-family: ${family}; font-weight: ${weight}; font-style: ${style}; font-display: block;
  src: url(${font(file)}) format("woff2");${range ? ` unicode-range: ${range};` : ''}
}`,
  )
  .join('\n');

/** The names of the games whose position comes from a recorded game. */
export const drawn = ({ ROOMS }) => {
  const names = ROOMS.flatMap(({ rows }) => rows.flat())
    .flatMap((item) => item.stack ?? item)
    .filter(({ recorded }) => recorded)
    .map(({ name }) => name);
  return `${names.slice(0, -1).join(', ')} and ${names.at(-1)}`;
};

const round = (number) => Number(number.toFixed(3));

/** Lines of code that keep their indentation when they are too long for the page. */
export const lines = (code) =>
  `<code>${code.split('\n').map((line) => `<i style="--in:${line.length - line.trimStart().length}">${escape(line.trim())}</i>`).join('')}</code>`;

/** The text of an own game file, cut before the lines at which its parts begin. */
export function ownParts(text, parts) {
  const lines = text.trimEnd().split('\n');
  const starts = parts.map(([start]) => {
    const at = lines.findIndex((line) => line.startsWith(start));
    if (at < 0) throw new Error(`The game file has no line ${start}`);
    return at;
  });
  return parts.map(([, note], at) => [lines.slice(starts[at], starts[at + 1]).join('\n'), note]);
}

export function document(words, layouts, parts) {
  const image = ({ file, width, height }, alt, how = 'loading="lazy"') =>
    `<img src="${data(file, 'image/webp')}" width="${width}" height="${height}" alt="${escape(alt)}" ${how} decoding="async">`;

  const about = new Map(parts.wall.games.map((game) => [game.name, game]));

  const table = () => {
    const names = Object.keys(layouts).filter((name) => name !== 'paper');
    const boards = parts.table.boards.map(({ title, file, width, height }, at) => {
      // Its place and width in percent for each layout, or nothing where it did not fit.
      const vars = names.flatMap((name) => {
        const { width: across, height: down } = layouts[name];
        const spot = parts.table.laid[name].find((laid) => laid.title === title);
        const [x, y, w] = spot ? [spot.x / across, spot.y / down, spot.w / across].map((part) => round(part * 100)) : [0, 0, 0];
        return [`--${name[0]}x:${x}`, `--${name[0]}y:${y}`, `--${name[0]}w:${w}`];
      });
      return `<img src="${data(file, 'image/webp')}" width="${width}" height="${height}" alt="" data-name="${escape(title)}" style="${vars.join(';')};--n:${(at * 37) % parts.table.boards.length}">`;
    });
    return `<header class="table" id="top">
  <div class="boards" role="img" aria-label="${escape(`A dark table covered with boards from the collection as they stand before the first move, among them ${words.OPENING_TABLE.slice(0, 16).map(([name]) => name).join(', ')}`)}">
${boards.join('\n')}
  </div>
  <div class="title"><h1>${words.TITLE.split(' ').map((word) => `<span>${word}</span>`).join(' ')}</h1>
  <p>${words.TAGLINE}</p></div>
  <p class="tag" aria-hidden="true" hidden></p>
</header>`;
  };

  let number = 0;
  const caption = ({ name, facts, text }) =>
    `<figcaption><h3>${escape(name)}</h3><p class="when">${escape(facts)}</p><p>${escape(text)}</p></figcaption>`;
  const figure = (item) => {
    if (item.stack) {
      const flat = 1 / item.stack.reduce((sum, one) => sum + 1 / ratio(one), 0);
      return `<div class="stack" style="--r:${round(flat * 0.93)}">${item.stack.map(figure).join('\n')}</div>`;
    }
    const shot = parts.walk.get(item);
    const narrow = ratio(item) < 0.62 ? ' narrow' : '';
    return `<figure class="game${narrow}" style="--r:${round(ratio(item))}"><button type="button" class="open" data-at="${number++}" data-how="${escape(item.how)}" aria-label="Enlarge the picture of ${escape(item.name)}">${image(shot, `${item.name}. ${item.alt}`)}</button>${caption(item)}</figure>`;
  };
  const ratio = (item) => {
    const { width, height } = parts.walk.get(item);
    return width / height;
  };
  const row = (items) => {
    if (items.feature) {
      const item = items.feature;
      return `<div class="feature"><figure class="game"><button type="button" class="open" data-at="${number++}" data-how="${escape(item.how)}" aria-label="Enlarge the picture of ${escape(item.name)}">${image(parts.walk.get(item), `${item.name}. ${item.alt}`)}</button></figure>
<div class="beside">${caption(item).replaceAll('figcaption', 'div')}${image({ file: parts.crop, width: item.crop.w, height: item.crop.h }, item.crop.alt)}</div></div>`;
    }
    const total = items.reduce((sum, item) => sum + (item.stack ? 0.8 : ratio(item)), 0);
    return `<div class="row n${items.length}" style="--sum:${round(total)}">${items.map(figure).join('\n')}</div>`;
  };
  const room = ({ id, title, lead, rows }) => `<section class="room" id="${id}" aria-labelledby="${id}-title">
<div class="heading"><h2 id="${id}-title">${escape(title)}</h2>${lead ? `<p class="lead">${escape(lead)}</p>` : ''}</div>
${rows.map(row).join('\n')}
</section>`;

  const { REPLAYS, PHONE, WEBSITE, OWN, WALL_WORDS, RIGHT, CREDITS, INTRO } = words;

  const replays = `<section class="play" id="play" aria-labelledby="play-title">
<div class="heading"><h2 id="play-title">${escape(REPLAYS.title)}</h2><p class="lead">${escape(REPLAYS.lead)}</p></div>
<div class="stage" tabindex="0" role="group" aria-label="A game to step through. Left and right arrows go back and forward, the space bar plays.">
  <div class="board" aria-live="off"></div>
  <div class="desk">
    <div class="choose" role="group" aria-label="Choose a game">${parts.replays
      .map(({ name, data }, at) => `<button type="button" data-game="${at}" aria-pressed="false"><span class="small"></span>${escape(JSON.parse(data).title)}</button>`)
      .join('')}</div>
    <h3></h3><p class="about"></p>
    <output></output>
    <input type="range" min="0" value="0" aria-label="Turn">
    <div class="keys"><button type="button" class="go">Play</button><button type="button" data-step="-1">Back</button><button type="button" data-step="1">Forward</button></div>
  </div>
</div>
</section>`;

  const phone = ([name, alt, wide]) => {
    const shot = parts.shots.get(`iphone/${name}`);
    return `<figure class="phone${wide ? ' wide' : ''}"><button type="button" class="open" data-at="${number++}" aria-label="Enlarge this screen">${image(shot, alt)}</button></figure>`;
  };
  const phones = `<section class="phones" id="iphone" aria-labelledby="iphone-title">
<div class="heading"><h2 id="iphone-title">${escape(PHONE.title)}</h2><p class="lead">${escape(PHONE.lead)}</p></div>
${PHONE.stories
  .map(({ title, text, shots }) => `<div class="story${{ 2: ' two', 4: ' many' }[shots.length] ?? ''}"><div class="words"><h3>${escape(title)}</h3><p>${escape(text)}</p></div>
<div class="shots">${shots.map(phone).join('\n')}</div></div>`)
  .join('\n')}
</section>`;

  const screen = ([name, alt, says]) => {
    const shot = parts.shots.get(`web/${name}`);
    return `<figure class="screen"><button type="button" class="open" data-at="${number++}" aria-label="Enlarge this screen">${image(shot, alt)}</button><figcaption><p>${escape(says)}</p></figcaption></figure>`;
  };
  const website = `<section class="website" id="website" aria-labelledby="website-title">
<div class="heading"><h2 id="website-title">${escape(WEBSITE.title)}</h2><p class="lead">${escape(WEBSITE.lead)}</p></div>
<div class="screens">${WEBSITE.shots.map(screen).join('\n')}</div>
</section>`;

  const own = `<section class="own" id="own" aria-labelledby="own-title">
<div class="heading"><h2 id="own-title">${escape(OWN.title)}</h2><p class="lead">${escape(OWN.lead)}</p></div>
<div class="bench">
<div class="file"><p class="name">${OWN.file}</p>${ownParts(parts.own, OWN.parts)
    .map(([code, note]) => `<div class="part">${lines(code)}<p>${escape(note)}</p></div>`)
    .join('\n')}</div>
<div class="result">${OWN.shots.map(screen).join('\n')}</div>
</div>
</section>`;

  const { across, side } = WALL;
  const per = across ** 2;
  const wall = `<section class="all" id="all" aria-labelledby="all-title">
<div class="heading"><h2 id="all-title">${escape(WALL_WORDS.title)}</h2><p class="lead">${escape(WALL_WORDS.lead)}</p></div>
<div class="find"><label>Light up <input type="search" autocomplete="off" spellcheck="false" placeholder="India"></label>
<div class="tries" role="group" aria-label="Things to try">${WALL_WORDS.tries.map((word) => `<button type="button">${word}</button>`).join('')}</div>
<output>${escape(WALL_WORDS.hint)}</output></div>
<div class="around"><div class="scroll"><div class="wall" role="listbox" tabindex="0" aria-label="All 1,296 games" style="--side:${side}">${parts.wall.games
    .map(({ name }, at) => `<i id="g${at}" role="option" aria-label="${escape(name)}" class="s${Math.floor(at / per)}" style="--x:${at % across};--y:${Math.floor((at % per) / across)}"></i>`)
    .join('')}</div></div>
<div class="loupe" hidden><i></i><div><b></b><span class="when"></span><span class="kind"></span></div></div></div>
</section>`;
  const sheets = parts.wall.sheets
    .map((file, at) => `.s${at} { background-image: url(${data(file, 'image/webp')}); }`)
    .join('\n');

  const right = `<section class="right" id="right" aria-labelledby="right-title">
<div class="done"><h2 id="right-title">${escape(RIGHT.title)}</h2>${RIGHT.text.map((text) => `<p>${escape(text)}</p>`).join('\n')}</div>
<div class="open-ends"><h3>${escape(RIGHT.openTitle)}</h3><ul>${RIGHT.open.map((text) => `<li>${escape(text)}</li>`).join('\n')}</ul></div>
<p class="date">${escape(RIGHT.close)}</p>
</section>`;

  const credits = `<footer class="credits" id="credits"><h2>${escape(CREDITS.title)}</h2>
<div>${CREDITS.text.map((text) => `<p>${text}</p>`).join('\n')}<p class="made">${escape(CREDITS.made(drawn(words)))}</p></div></footer>`;

  const contents = [
    ['oldest', 'Walk through the games'],
    ['play', 'Play eight of them through'],
    ['iphone', 'See the iPhone app'],
    ['own', 'Write your own game'],
    ['all', 'Look at all 1,296'],
    ['right', 'How we know it plays right'],
  ];
  const json = (value) => value.replaceAll('</', '<\\/');

  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<title>${words.TITLE}, a showcase</title>
<meta name="description" content="${escape(words.TAGLINE)}">
<link rel="icon" href="data:,">
<style>
${FONTS}
${read('page.css')}
${sheets}
</style>
</head>
<body>
<a class="skip" href="#oldest">Skip to the games</a>
${table()}
<main>
<section class="intro"><p class="big">${escape(INTRO.big)}</p><div>${INTRO.text.map((text) => `<p>${escape(text)}</p>`).join('')}<p>${escape(INTRO.open)}</p>
<nav aria-label="On this page"><ul>${contents.map(([id, text]) => `<li><a href="#${id}">${text}</a></li>`).join('')}</ul></nav></div></section>
${words.ROOMS.map(room).join('\n')}
${replays}
${phones}
${website}
${own}
${wall}
${right}
</main>
${credits}
<dialog class="large" aria-label="A picture in full size"><div class="picture"></div><div class="below"><div class="said"></div><div class="keys"><button type="button" data-turn="-1">Previous</button><button type="button" data-turn="1">Next</button><button type="button" class="close">Close</button></div></div></dialog>
<script type="application/json" id="games">${json(JSON.stringify(parts.wall.games.map(({ name, kind, facts }) => [name, kind, facts])))}</script>
${parts.replays.map(({ data, text }) => `<script type="application/json" class="replay" data-about="${escape(text)}">${json(data)}</script>`).join('\n')}
<script>
${read('player.js').split('// Fills an element')[0]}
${read('page.client.js')}
</script>
</body>
</html>
`;
}
