/** The app's own words for numbers of things. */
import type { Player } from '../engine/protocol.ts';

/** Tells the styles how long the longest word of a title is, so that it fits on a line. */
export const fitting = (title: string) => ({
  '--letters': Math.max(8, ...title.split(/[\s-]+/).map((word) => word.length)),
});

/** A number as it is written in a text: 1,296. */
export const written = (count: number) => count.toLocaleString('en');

export const players = (count: number) => (count === 1 ? '1 player' : `${count} players`);

export const moves = (count: number) =>
  count === 0 ? 'Not started' : count === 1 ? '1 move' : `${count} moves`;

/** What is kept on this device. */
export function kept(games: { over: boolean }[]): string {
  const over = games.filter((game) => game.over).length;
  const all = games.length === 1 ? '1 saved game' : `${games.length} saved games`;
  if (!over) return all;
  return over === games.length ? `${all}, finished` : `${all}, ${over} of them finished`;
}

const ORDINALS = ['1st', '2nd', '3rd'];
const ordinal = (place: number) => ORDINALS[place - 1] ?? `${place}th`;

/** The place that a player finished in. Those who share places all have the middle one as rank. */
export function place(rank: number, all: Pick<Player, 'rank'>[]): string {
  const sharing = all.filter((other) => other.rank === rank).length;
  const best = ordinal(Math.round(rank - (sharing - 1) / 2));
  return sharing > 1 ? `Shared ${best}` : best;
}
