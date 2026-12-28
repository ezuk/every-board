/** The boards: which game, and how its position is reached. */
import * as site from './lib.mjs';

const WIDTH = 640;

function game(file, id, { seats = ['computer'], people, until, script, ticks, options, shows, quality = 'good', width = WIDTH, scale = 3.5 }) {
  return {
    file,
    game: id,
    shows,
    quality,
    async take(browser) {
      const page = await site.open(browser, { width, height: 900, scale, settings: { hints: false } });
      if (site.kept(file)) await site.restore(page, file);
      else {
        await site.start(page, id, seats, options);
        // A script is a list of moves, or prepares something that plays them.
        if (typeof script === 'string') await site.moves(page, script);
        else if (script) await script()(page);
        if (until) await site.computer(page, until);
        // Games without players move on when asked.
        for (let at = 0; at < (ticks ?? 0); at++) await site.choose(page, 'Continue');
        await site.keep(page, file, people);
        await site.restore(page, file);
      }
      await site.fit(page, width);
      await page.mouse.move(0, 0);
      await site.cut(page, file);
    },
  };
}

const B = 'board';
export const GAMES = [];
export const add = (...args) => GAMES.push(game(...args));

// Morphy against the Duke of Brunswick and Count Isouard, Paris 1858.
export const OPERA =
  'E2-E4 E7-E5 G1-F3 D7-D6 D2-D4 C8-G4 D4-E5 G4-F3 D1-F3 D6-E5 F1-C4 G8-F6 F3-B3 D8-E7 ' +
  'B1-C3 C7-C6 C1-G5 B7-B5 C3-B5 C6-B5 C4-B5 B8-D7 E1-C1 A8-D8 D1-D7 D8-D7 H1-D1 E7-E6';

/** Go moves as players write them (no column I), as this board names them. */
const go = (list) =>
  list
    .split(' ')
    .map((at) => 'ABCDEFGHIJKLMNOPQRS'['ABCDEFGHJKLMNOPQRST'.indexOf(at[0])] + at.slice(1))
    .join(' ');

add('chess', `${B}/war/replacement/checkmate/chess/Chess`, { seats: ['human'], script: OPERA });
add('go', `${B}/space/territory/Go`, {
  seats: ['human'],
  script: go(
    'Q16 D4 Q4 D16 O17 R14 Q18 R17 K17 F3 C6 D2 C3 K3 F17 C14 D18 C17 O3 R6 Q2 R3 ' +
      'C10 R10 K4 H3 H17 D12 R8 P10 O5 M16 M18 L16 J16 L18 K18 L17',
  ),
});
add('shogi', `${B}/war/replacement/checkmate/shogi/Shogi`, {
  seats: ['human'],
  // An opening with an early bishop trade; the second "H8" takes the promotion.
  script:
    'C3-C4 G7-G6 H3-H4 B7-B6 H4-H5 B6-B5 D1-C2 F9-G8 B2-H8 H8 G9-H8 C1-B2 C9-C8 B2-C3 D7-D6 ' +
    'H5-H6 H7-H6 H2-H6 *fuhyo@H7 H6-H4 H8-G7 G1-G2 C8-D7 F3-F4 E9-D8 G2-F3 D7-E6 E1-F2',
});
add('xiangqi', `${B}/war/replacement/checkmate/xiangqi/Xiangqi`, {
  seats: ['human'],
  script:
    'H3-E3 H10-G8 H1-G3 I10-H10 I1-H1 B10-C8 C4-C5 G7-G6 H1-H7 H8-I8 H7-G7 I8-I4 E3-E7 C8-E7',
});

const computed = (file, id, until, more = {}) => add(file, `${B}/${id}`, { until, ...more });
computed('backgammon', 'race/escape/Backgammon', 30);
computed('english-draughts', 'war/leaping/diagonal/English Draughts', 30);
computed('nine-mens-morris', "space/line/Nine Men's Morris", 26);
computed('hex', 'space/connection/Hex', 40);
computed('reversi', 'space/territory/Reversi', 36);
computed('chinese-checkers', 'race/fill/Chinese Checkers', 40);
computed('royal-game-of-ur', 'race/escape/Royal Game of Ur', 80);
computed('senet', 'race/escape/Senet', 30);
computed('mehen', 'war/replacement/eliminate/all/Mehen', 36);
computed('58-holes', 'race/escape/58 Holes', 30);
computed('hnefatafl', 'war/custodial/Hnefatafl', 30);
computed('pachisi', 'race/escape/Pachisi', 140);
computed('gyan-chaupar', 'race/reach/Gyan Chaupar', 24);
computed('chaturanga', 'war/replacement/checkmate/chaturanga/Chaturanga', 30);
computed('rithmomachia', 'war/replacement/eliminate/target/Rithmomachia', 30);
computed('oware', 'sow/two_rows/Oware', 18);
computed('bao', 'sow/four_rows/Bao Kiswahili (East Africa)', 16);
computed('adugo', 'hunt/Adugo', 20);
computed('fox-and-geese', 'hunt/Fox and Geese', 20);
computed('havannah', 'space/connection/Havannah', 40);
computed('yavalath', 'space/line/Yavalath', 16);
computed('trax', 'space/connection/Trax', 16);
computed('azteka', 'space/pattern/Azteka', 16);
computed('paintscape', 'space/territory/Paintscape', 30);
computed('feed-the-ducks', 'space/group/Feed the Ducks', 16);
computed('omega', 'space/group/Omega', 30);
computed('quoridor', 'race/reach/Quoridor', 20);
computed('pylos', 'race/reach/Pylos', 20);
computed('triad', 'war/replacement/eliminate/all/Triad', 24);
add('windflowers', 'experimental/Windflowers', { until: 20 });
add('branching-coral', 'experimental/Branching Coral', { until: 30 });
add('morpharaoh', 'experimental/Morpharaoh', { until: 24 });
add('tennessee-waltz', 'experimental/Tennessee Waltz', { until: 30 });
add('taikyoku-shogi', `${B}/war/replacement/checkmate/shogi/Taikyoku Shogi`, {
  until: 12,
  width: 900,
});
add('game-of-life', 'simulation/Game of Life', { ticks: 7 });
add('block-dominoes', 'dominoes/Block', { until: 14 });

// Saved as a person against the computer, so the computer's army stays face down.
add('lattaque', `${B}/war/replacement/eliminate/target/L'attaque`, {
  until: 120,
  people: ['human', 'computer'],
});

// What each picture shows, and how good it is.
const NOTES = {
  chess: ['excellent', 'Morphy against the Duke of Brunswick and Count Isouard, Paris 1858, after 14 moves each, entered by touch'],
  go: ['excellent', 'A 19 by 19 opening with corner fights, 38 moves entered by touch'],
  shogi: ['excellent', 'A bishop trade opening entered by touch: a captured bishop in each hand, pawns exchanged and dropped'],
  xiangqi: ['good', 'A cannon opening of 14 moves entered by touch'],
  backgammon: ['good', 'The computer against itself, about 30 decisions, with the dice as thrown'],
  'english-draughts': ['good', 'The computer against itself, about 30 moves, pieces already taken'],
  'nine-mens-morris': ['good', 'The computer against itself, about 26 moves'],
  hex: ['good', 'The computer against itself, about 40 moves of two chains'],
  reversi: ['good', 'The computer against itself, about 36 moves'],
  'chinese-checkers': ['excellent', 'The computer against itself, about 40 moves, pieces crossing the star'],
  'royal-game-of-ur': ['good', 'The computer against itself, about 80 decisions'],
  senet: ['excellent', 'The computer against itself, about 30 decisions'],
  mehen: ['good', 'The computer against itself, about 36 decisions, on the coiled snake board'],
  '58-holes': ['excellent', 'The computer against itself, about 30 decisions'],
  hnefatafl: ['excellent', 'The computer against itself, about 30 moves, king and defenders under attack'],
  pachisi: ['good', 'The computer against itself, about 140 decisions, pieces on the cross'],
  'gyan-chaupar': ['excellent', 'The computer against itself on the snakes and ladders board of Gyan Chaupar'],
  chaturanga: ['excellent', 'The computer against itself, about 30 moves'],
  rithmomachia: ['excellent', 'The computer against itself, about 30 moves of the medieval number game'],
  oware: ['good', 'The computer against itself, about 18 sowings, seeds counted in each pit'],
  bao: ['usable', 'Bao Kiswahili, four rows, the computer against itself, about 16 moves'],
  adugo: ['good', 'The computer against itself: a jaguar hunted by dogs'],
  'fox-and-geese': ['good', 'The computer against itself, about 20 moves'],
  havannah: ['good', 'The computer against itself, about 40 moves'],
  yavalath: ['good', 'The computer against itself, about 16 moves'],
  trax: ['good', 'The computer against itself, about 16 tiles laid'],
  azteka: ['good', 'The computer against itself, about 16 moves'],
  paintscape: ['excellent', 'The computer against itself, about 30 moves'],
  'feed-the-ducks': ['good', 'The computer against itself, about 16 moves'],
  omega: ['good', 'The computer against itself, about 30 moves'],
  quoridor: ['excellent', 'The computer against itself, about 20 moves, walls and runners'],
  pylos: ['good', 'The computer against itself, about 20 moves, a pyramid being built'],
  triad: ['good', 'A three player game, the computer in every seat, about 24 moves'],
  windflowers: ['excellent', 'The computer against itself, about 20 moves'],
  'branching-coral': ['good', 'The computer against itself, about 30 moves'],
  morpharaoh: ['excellent', 'The computer against itself, about 24 moves'],
  'tennessee-waltz': ['good', 'The computer against itself, about 30 moves'],
  'taikyoku-shogi': ['excellent', 'Taikyoku Shogi, 36 by 36 squares, the computer playing both sides for 12 moves'],
  'game-of-life': ['usable', "Conway's Game of Life, a lightweight spaceship after 7 ticks"],
  lattaque: ['good', "L'attaque after both armies were set out and some fighting, seen by the first player"],
  'block-dominoes': ['good', 'Block dominoes, the computer against itself, about 14 decisions'],
};
for (const each of GAMES)
  if (NOTES[each.file]) [each.quality, each.shows] = NOTES[each.file];
