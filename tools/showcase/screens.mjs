/** Whole screens: a computer's window at 1440 by 900, and a phone's. */
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { OPERA } from './games.mjs';
import * as site from './lib.mjs';

export const SCREENS = [];
const DESK = { width: 1440, height: 900, scale: 2 };
const PHONE = { width: 390, height: 844, scale: 3, phone: true };
const CHESS = 'board/war/replacement/checkmate/chess/Chess';
/** Morphy's game up to 9...b5, and from there to the mate. */
const MIDDLE = OPERA.split(' ').slice(0, 18).join(' ');
const MATE = `${OPERA} B5-D7 F6-D7 B3-B8 D7-B8 D1-D8`;

function screen(file, game, shows, run, { size = DESK, settings, quality = 'good' } = {}) {
  SCREENS.push({
    file,
    game,
    shows,
    quality,
    async take(browser) {
      const page = await site.open(browser, { ...size, settings });
      await run(page);
      await page.mouse.move(0, 0);
      await page.waitForTimeout(1500);
      await page.screenshot({ path: join(site.OUT, `${file}.png`) });
    },
  });
}

/** Takes the mark of the keyboard off the board. */
const blur = (page) => page.evaluate(() => document.activeElement?.blur());

/** The library, all of it or only what fits a kind or some words. */
const library = ({ kind, words } = {}) => async (page) => {
  await page.goto('./');
  await page.locator('h2#all').waitFor();
  if (kind) await page.getByRole('button', { name: kind, exact: true }).click();
  if (words) await page.getByRole('searchbox').fill(words);
  await blur(page);
  await page.waitForTimeout(3000);
};

const chess = (list) => async (page) => {
  await site.start(page, CHESS, ['human']);
  await site.moves(page, list);
  await blur(page);
};

const touching = async (page) => {
  await chess(MIDDLE)(page);
  await site.touch(page, site.square('B3'));
  await blur(page);
};

screen('screen-library', 'library', 'The library with the chess family chosen', library({ kind: 'Chess family' }));
screen('screen-library-dark', 'library', 'The library in the dark look', library({ kind: 'Chess family' }), {
  settings: { appearance: 'dark' },
});
screen(
  'screen-game-page',
  'Acedrex de los Cuatros Tiempos',
  'The page of one game: its board, rules, rulesets and options',
  async (page) => {
    await library({ kind: 'Chess family' })(page);
    await page.locator('a, button').filter({ hasText: /^Acedrex de los Cuatros/ }).first().click();
    await page.getByRole('button', { name: 'Play', exact: true }).and(page.locator(':enabled')).waitFor();
  },
);
screen(
  'screen-table-moves',
  'Chess',
  'The queen is picked up and the squares it can go to are marked (Morphy, Paris 1858, played move by move)',
  touching,
);
screen('screen-move-list', 'Chess', 'The list of moves so far, opened from the More menu', async (page) => {
  await chess(MIDDLE)(page);
  await page.getByRole('button', { name: 'More' }).click();
  await page.getByRole('button', { name: 'Moves so far' }).click();
  await page.getByRole('dialog').locator('li').last().waitFor();
});
screen(
  'screen-result',
  'Chess',
  "The end of a game: the mate that finishes Morphy's opera house game",
  chess(MATE),
);
screen('screen-settings', 'settings', 'The settings', async (page) => {
  await page.goto('./#/settings');
});

const own = async (page) => {
  await library({ words: 'hex chess' })(page);
  await page.getByTestId('file').setInputFiles(join(site.HERE, 'pinch-four.lud'));
  const play = page.getByRole('button', { name: 'Play', exact: true });
  await play.and(page.locator(':enabled')).waitFor();
};
screen(
  'screen-own-file-page',
  'Pinch Four (own file)',
  'A small game written for the showcase, just opened from a .lud file on disk',
  own,
);
screen(
  'screen-own-file-played',
  'Pinch Four (own file)',
  'The same file in play against the computer',
  async (page) => {
    await own(page);
    await site.seat(page, ['human', 'computer']);
    await page.getByRole('button', { name: 'Play', exact: true }).click();
    await page.locator('.table').waitFor();
    // Takes the free cell nearest the middle each turn.
    for (let turn = 0; turn < 5; turn++) {
      await page.waitForFunction(
        () =>
          !document.querySelector('.table[data-busy]') &&
          document.querySelector('.table [role=option][data-use=open]'),
      );
      if (await site.over(page)) break;
      const names = await page.locator('[role=option][data-use=open]').allTextContents();
      const liked = ['D4', 'C4', 'E5', 'D3', 'D5', 'C3', 'E4', 'B2', 'F6', 'C5', 'E3', 'B4'];
      const name = liked.find((at) => names.includes(`${at}, empty`)) ?? names[0].split(',')[0];
      await site.touch(page, site.square(name));
    }
    await page.waitForFunction(() => !document.querySelector('.table[data-busy]'));
    await blur(page);
  },
);

screen(
  'screen-table-dark',
  'Chinese Checkers',
  'A table in the dark look',
  async (page) => {
    await site.restore(page, 'chinese-checkers');
    await blur(page);
  },
  { settings: { appearance: 'dark' } },
);

screen(
  'screen-pass-device',
  "L'attaque",
  "Two people and hidden pieces: the page that asks to pass the device on, in the middle of a game",
  async (page) => {
    // The saved game of the board picture, with a person in each seat.
    const save = JSON.parse(readFileSync(site.saveFile('lattaque'), 'utf8'));
    const path = join(site.OUT, '../lattaque-two.json');
    writeFileSync(path, JSON.stringify({ ...save, seats: ['human', 'human'] }));
    await site.openFile(page, path);
    await page.locator('.pass').waitFor();
  },
);

screen('phone-library', 'library', 'The library on a phone', library(), { size: PHONE });
screen(
  'phone-game-page',
  'Backgammon',
  'The page of a game on a phone',
  async (page) => site.gamePage(page, 'board/race/escape/Backgammon'),
  { size: PHONE },
);
screen('phone-table', 'Chess', 'A table on a phone with the queen picked up', touching, {
  size: PHONE,
});
