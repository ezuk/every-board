/** Choosing among the places of a scene: by a finger, and by arrow keys. */
import type { Pos, Scene, Spot } from '../engine/protocol.ts';
import { scaleOf, screenOf, within, type Placed } from './coords.ts';

/** A place that does something when touched. */
export interface Usable {
  panel: number;
  spot: number;
}

export const usable = (scene: Scene): Usable[] =>
  scene.panels.flatMap((panel, number) =>
    panel.spots.flatMap((spot, at) => (spot.use === 'none' ? [] : [{ panel: number, spot: at }])),
  );

export const spotOf = (scene: Scene, { panel, spot }: Usable): Spot | undefined =>
  scene.panels[panel]?.spots[spot];

/** The usable place of a panel that is nearest to a point, or else the first one of all. */
export function nearest(scene: Scene, places: Usable[], panel: number, to: Pos) {
  let best = places[0];
  let least = Infinity;
  for (const place of places) {
    const at = place.panel === panel && spotOf(scene, place)?.at;
    if (!at) continue;
    const away = Math.hypot(at.x - to.x, at.y - to.y);
    if (away < least) [best, least] = [place, away];
  }
  return best;
}

/** How far a finger reaches, in CSS pixels. */
const FINGER = 22;

/** How far a finger reaches on a panel, in the panel's units. */
export const fingerOn = (placed: Placed): number => FINGER / scaleOf(placed);

/** Whether a finger on a panel is on a usable place, or near one. */
export function usableAt(scene: Scene, placed: Placed, point: Pos): boolean {
  const finger = within(placed, point);
  const spots = scene.panels[placed.panel]?.spots ?? [];
  return spots.some(
    ({ use, at, reach }) =>
      use !== 'none' &&
      Math.hypot(at.x - finger.x, at.y - finger.y) <= Math.max(reach, fingerOn(placed)),
  );
}

export type Direction = 'up' | 'down' | 'left' | 'right';

const TOWARDS = {
  up: [0, -1],
  down: [0, 1],
  left: [-1, 0],
  right: [1, 0],
} as const;

/** The nearest of the points in a direction from one of them, preferring those straight ahead. */
export function towards(points: Pos[], from: number, direction: Direction): number {
  const start = points[from];
  if (!start) return from;
  const [dx, dy] = TOWARDS[direction];
  let best = from;
  let least = Infinity;
  points.forEach((point, at) => {
    const along = (point.x - start.x) * dx + (point.y - start.y) * dy;
    const across = Math.abs((point.x - start.x) * dy - (point.y - start.y) * dx);
    if (along < 0.5) return;
    const cost = along + 2 * across + (across > along ? 10 * along + across : 0);
    if (cost < least) [best, least] = [at, cost];
  });
  return best;
}

export const screenPoints = (scene: Scene, placed: Placed[], spots: Usable[]): Pos[] =>
  spots.map((place) => {
    const at = spotOf(scene, place)?.at;
    return (at && screenOf(placed, place.panel, at)) ?? { x: 0, y: 0 };
  });
