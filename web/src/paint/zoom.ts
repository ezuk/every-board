/** Looking closer at a panel. */
import type { Pos } from '../engine/protocol.ts';
import { within, type Placed, type Window } from './coords.ts';

export interface Zoom {
  /** 1 shows the whole panel. */
  by: number;
  /** The middle of what is shown, in the panel's units. */
  x: number;
  y: number;
}

export interface Size {
  width: number;
  height: number;
}

/** A panel that can be looked at more closely. */
export interface Board extends Size {
  /** How many times it can be enlarged. */
  zoom: number;
}

export const whole = ({ width, height }: Size): Zoom => ({ by: 1, x: width / 2, y: height / 2 });

const clamp = (value: number, low: number, high: number) => Math.min(Math.max(value, low), high);

/** How large a panel can be in a box, compared with its own units. */
const fit = (size: Size, box: Size) => Math.min(box.width / size.width, box.height / size.height);

/**
 * The room around a panel as large as its box on the screen, in the panel's units, when the whole
 * panel is just visible.
 */
export function frame(size: Size, box: Size): Size {
  const scale = fit(size, box);
  return scale > 0 ? { width: box.width / scale, height: box.height / scale } : size;
}

/** The screen of a small phone. */
const PHONE = { width: 375, height: 500 };

/**
 * A board with the zoom for its box on the screen, from the one that the engine gives for a small
 * phone. In a smaller box it can be enlarged further.
 */
export function inBox(board: Board, box: Size): Board {
  const scale = fit(board, box);
  return scale > 0
    ? { ...board, zoom: board.zoom * Math.max(1, fit(board, PHONE) / scale) }
    : board;
}

/** The same zoom, kept on the panel. */
export function inside(size: Board, room: Size, { by, x, y }: Zoom): Zoom {
  const near = clamp(by, 1, size.zoom);
  const along = (at: number, shown: number, all: number) =>
    shown >= all ? all / 2 : clamp(at, shown / 2, all - shown / 2);
  return {
    by: near,
    x: along(x, room.width / near, size.width),
    y: along(y, room.height / near, size.height),
  };
}

export function windowOf(room: Size, zoom: Zoom): Window {
  const width = room.width / zoom.by;
  const height = room.height / zoom.by;
  return { x: zoom.x - width / 2, y: zoom.y - height / 2, width, height };
}

/** Closer or further by a factor, with one point of the panel staying where it is. */
export function zoomAt(size: Board, room: Size, zoom: Zoom, factor: number, fixed: Pos): Zoom {
  const by = clamp(zoom.by * factor, 1, size.zoom);
  const keep = zoom.by / by;
  return inside(size, room, {
    by,
    x: fixed.x + (zoom.x - fixed.x) * keep,
    y: fixed.y + (zoom.y - fixed.y) * keep,
  });
}

const middle = (points: Pos[]): Pos => ({
  x: points.reduce((sum, { x }) => sum + x, 0) / points.length,
  y: points.reduce((sum, { y }) => sum + y, 0) / points.length,
});

/** How far two fingers are apart, or 0 for one. */
const spread = ([a, b]: Pos[]) => (a && b ? Math.hypot(a.x - b.x, a.y - b.y) : 0);

/** The zoom after one or two fingers have moved, given by where they are on the screen. */
export function dragged(
  size: Board,
  room: Size,
  zoom: Zoom,
  placed: Placed,
  from: Pos[],
  to: Pos[],
): Zoom {
  const before = within(placed, middle(from));
  const after = within(placed, middle(to));
  const factor = spread(from) > 0 ? spread(to) / spread(from) : 1;
  const [x, y] = [zoom.x + before.x - after.x, zoom.y + before.y - after.y];
  return zoomAt(size, room, inside(size, room, { by: zoom.by, x, y }), factor, before);
}
