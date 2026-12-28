/** Engines and apps with something wrong, each of which the all-games test has to notice. */
import { expect, test, type Page } from '@playwright/test';

import type { Case } from '../src/testing/pack.ts';
import { passes, read, run, write } from './site.ts';

/** Two games of a few moves each. */
const short = read().cases.filter(({ turns }) => turns.length < 20);
const all = short.length;

/** Which numbers go down, by how many recordings. */
type Lost = [match: number, display: number, touch: number];

async function expectLost(page: Page, tests: string, lost: Lost, why: RegExp) {
  const report = await run(page, tests);
  const problems = [...report.done.values()].map(({ problem }) => problem).filter(Boolean);
  expect(report.done.size).toBe(all);
  expect(passes(report), problems.join('\n')).toEqual(lost.map((each) => all - each));
  expect(problems[0]).toMatch(why);
}

/**
 * What the Worker does with the text of one answer: the first after a move in which `at` is found.
 * `text` is the answer, and `post` sends a message.
 */
const ENGINES: [what: string, at: string, change: string, lost: Lost, why: RegExp][] = [
  [
    'a shape of an unknown kind',
    '"path"',
    `text.replace(/"path"/, '"circle"')`,
    [1, 1, 1],
    /answer\.view\..*expected/,
  ],
  [
    'a line that is endlessly wide',
    '"stroke":{',
    `text.replace(/"width":[\\d.]+(?=,"dash|})/, '"width":1e999')`,
    [0, 1, 0],
    /has no width/,
  ],
  [
    'an outline that breaks off',
    '"path":"M',
    `text.replace(/"path":"(M[^"]*?) [\\d.]+([A-Z"])/, '"path":"$1$2')`,
    [0, 1, 0],
    /outline .* cannot be read/,
  ],
  [
    'a colour that the app does not have',
    '"fill":"target"',
    `text.replace('"fill":"target"', '"fill":"glow"')`,
    [0, 1, 0],
    /unknown colour "glow"/,
  ],
  [
    'a piece at a place that is no number',
    '"pieces":[{',
    `text.replace(/("pieces":\\[{[^}]*?"x":)[\\d.]+/, '$1null')`,
    [1, 1, 1],
    /expected number/,
  ],
  [
    'a trap',
    '"view"',
    `(post({ is: 'failed', message: 'unreachable' }), '')`,
    [1, 1, 1],
    /broke down/,
  ],
  ['an answer that is cut off', '"view"', `text.slice(0, 99)`, [1, 1, 1], /JSON/],
  [
    'a refusal',
    '"view"',
    `'{"v":1,"request":1,"ok":false,"error":{"kind":"refused","message":"Not now"}}'`,
    [1, 0, 1],
    /move 1: Not now/,
  ],
];

for (const [what, at, change, lost, why] of ENGINES) {
  test(`an engine with ${what} is noticed`, async ({ page }, info) => {
    const tamper = `{
      const send = self.postMessage.bind(self);
      let views = 0;
      self.postMessage = (message) => {
        const { is, text } = message;
        const isMove = is === 'answer' && text.includes('"is":"view"') && ++views > 1;
        if (!isMove || self.spoiled || !text.includes(${JSON.stringify(at)})) return send(message);
        self.spoiled = true;
        const post = send;
        const changed = ${change};
        if (changed === text) throw new Error('nothing was changed');
        if (changed) send({ is, text: changed });
      };
    }`;
    let isFirst = true;
    await page.route(/worker-[^/]*\.js$/, async (route) => {
      const response = await route.fetch();
      // The Worker that takes its place is sound.
      const before = isFirst ? tamper : '';
      isFirst = false;
      await route.fulfill({ response, body: `${before}\n${await response.text()}` });
    });
    await expectLost(page, write(info.outputPath('tests'), short), lost, why);
  });
}

/** Changes what the app has painted or how the page behaves, in every recording. */
const APPS: [what: string, change: () => void, lost: Lost, why: RegExp][] = [
  [
    'paints pieces beside their places',
    () => {
      const move = () => {
        for (const piece of document.querySelectorAll('g[data-piece] > g')) {
          const look = piece.getAttribute('transform') ?? '';
          if (!look.startsWith('translate(9 0)')) {
            piece.setAttribute('transform', `translate(9 0) ${look}`);
          }
        }
      };
      new MutationObserver(move).observe(document, { subtree: true, childList: true });
    },
    [0, all, 0],
    /is not painted as it is/,
  ],
  [
    'leaves out what it cannot paint',
    () => {
      const remove = () => {
        for (const panel of document.querySelectorAll<SVGElement>('svg[data-panel]')) {
          if (panel.dataset.spoiled) continue;
          panel.dataset.spoiled = 'yes';
          panel.querySelector(':scope > path')?.remove();
        }
      };
      new MutationObserver(remove).observe(document, { subtree: true, childList: true });
    },
    [0, all, 0],
    /not every shape/,
  ],
  [
    'has an edge of the board off the screen',
    () => {
      const style = new CSSStyleSheet();
      style.replaceSync('main.table { transform: translateX(-40px); }');
      document.adoptedStyleSheets.push(style);
    },
    [0, all, 0],
    /panel 0 cannot be seen whole/,
  ],
  [
    'takes the board to be where it is not',
    () => {
      const measure: () => DOMRect = Reflect.get(Element.prototype, 'getBoundingClientRect');
      Element.prototype.getBoundingClientRect = function (this: Element) {
        const box = measure.call(this);
        if (this.matches('svg[data-panel]')) box.x += 9;
        return box;
      };
    },
    [0, 0, all],
    /shows another position where the finger goes/,
  ],
  [
    'does not notice fingers',
    () => {
      addEventListener('pointerdown', (event) => event.stopPropagation(), { capture: true });
    },
    [all, 0, all],
    /did nothing with a touch/,
  ],
];

for (const [what, change, lost, why] of APPS) {
  test(`an app that ${what} is noticed`, async ({ page }, info) => {
    await page.addInitScript(change);
    await expectLost(page, write(info.outputPath('tests'), short), lost, why);
  });
}

/** Recordings that do not say what the engine does. */
const RECORDINGS: [what: string, change: (first: Case) => Case, lost: Lost, why: RegExp][] = [
  [
    'has another end',
    (first) => ({ ...first, end: { ...first.end, status: 'Nobody knows' } }),
    [1, 0, 0],
    /expected "Nobody knows"/,
  ],
  [
    'was cut short',
    (first) => ({ ...first, turns: first.turns.slice(0, 2) }),
    [1, 0, 0],
    /expected/,
  ],
  [
    'could not be written',
    (first) => ({ ...first, problem: 'move 99: no' }),
    [1, 0, 1],
    /^move 99: no$/,
  ],
  ['is of an unknown game', (first) => ({ ...first, game: 'Nothing' }), [1, 1, 1], /./],
  [
    'offers a choice that there is none of',
    (first) => ({ ...first, turns: [{ do: [999], digest: '' }, ...first.turns] }),
    [1, 0, 1],
    /move 1: choice 999 is not offered/,
  ],
];

for (const [what, change, lost, why] of RECORDINGS) {
  test(`a recording that ${what} fails`, async ({ page }, info) => {
    const [first, ...others] = short;
    if (!first) throw new Error('The test pack is too small');
    await expectLost(page, write(info.outputPath('tests'), [change(first), ...others]), lost, why);
  });
}
