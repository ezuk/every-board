/** The shapes of the opening table: on a wide screen, a tablet, a phone and on paper. `words` are the
 * boxes kept free for the title and its sentence, and `sizes` how large each kind of board is. */
export const LAYOUTS = {
  wide: {
    width: 1600,
    height: 960,
    unit: 4,
    gap: 2,
    seed: 11,
    words: [[90, 250, 600, 170], [90, 420, 640, 170], [90, 610, 560, 110]],
    sizes: { xl: 290, l: 220, m: 160, s: 108, xs: 70 },
  },
  tablet: {
    width: 1000,
    height: 1240,
    unit: 4,
    gap: 2,
    seed: 5,
    words: [[60, 440, 560, 160], [60, 600, 590, 160], [60, 780, 560, 120]],
    sizes: { xl: 260, l: 200, m: 145, s: 96, xs: 64 },
  },
  phone: {
    width: 800,
    height: 1500,
    unit: 4,
    gap: 2,
    seed: 5,
    words: [[40, 560, 560, 160], [40, 720, 590, 160], [40, 900, 700, 170]],
    sizes: { xl: 270, l: 210, m: 160, s: 112, xs: 76 },
  },
  paper: {
    width: 1600,
    height: 1131,
    unit: 4,
    gap: 2,
    seed: 3,
    words: [[90, 330, 600, 170], [90, 500, 640, 170], [90, 690, 560, 120]],
    sizes: { xl: 300, l: 230, m: 168, s: 112, xs: 74 },
  },
};
