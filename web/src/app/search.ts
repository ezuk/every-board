/** Finding games in the library. */
import type { Listing } from '../engine/protocol.ts';

/**
 * The words of a text, each with a space before it, without case, accents and apostrophes:
 * "Men's" becomes " mens".
 */
export const plain = (text: string) =>
  text
    .normalize('NFKD')
    .replace(/[\p{Mark}'’‘`]/gu, '')
    .toLowerCase()
    .split(/[^\p{Letter}\p{Number}]+/u)
    .filter(Boolean)
    .map((word) => ` ${word}`)
    .join('');

export interface Filter {
  words: string;
  kind: string;
  /** 0 means any number. */
  players: number;
}

export const EVERYTHING: Filter = { words: '', kind: '', players: 0 };

/** Each game with its place in the library, and what searching compares. */
export function index(games: Listing[]) {
  return games.map((game, at) => ({
    game,
    at,
    names: [game.name, ...(game.aliases ?? [])].map(plain),
    kind: plain(game.kind),
  }));
}

export type Indexed = ReturnType<typeof index>;

/** How far a game is from what is wanted: 0 for its very name, and Infinity if it does not fit. */
function distance(wanted: string, { names, kind }: Indexed[number]): number {
  if (names[0] === wanted) return 0;
  if (names.includes(wanted)) return 1;
  if (names.some((name) => name.startsWith(wanted))) return 2;
  if (names.some((name) => name.includes(wanted))) return 3;
  // The words in any order, and parts of words.
  const words = wanted.trim().split(' ');
  if (names.some((name) => words.every((word) => name.includes(word)))) return 4;
  const all = names.join('') + kind;
  return words.every((word) => all.includes(word)) ? 5 : Infinity;
}

/** The games that fit, the closest names first and otherwise in the order of the library. */
export function find(games: Indexed, { words, kind, players }: Filter): Indexed {
  const wanted = plain(words);
  const fits = games.filter(
    ({ game }) => (!kind || game.kind === kind) && (!players || game.players === players),
  );
  if (!wanted) return fits;
  return fits
    .map((game) => ({ game, away: distance(wanted, game) }))
    .filter(({ away }) => away < Infinity)
    .sort((a, b) => a.away - b.away)
    .map(({ game }) => game);
}
