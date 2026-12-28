/**
 * Where things are on the screen. `locate` turns a position on the screen into a panel and a position
 * on it, and `screenOf` is its inverse. All touches and all sliding pieces go through them.
 */
import type { Panel, Pos } from '../engine/protocol.ts';

/** A rectangle on the screen, in CSS pixels. */
export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** The part of a panel that is shown, in the panel's own units. */
export interface Window {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** A panel as it is on the screen: its window, centred and as large as its box allows. */
export interface Placed {
  panel: number;
  box: Box;
  window: Window;
}

/** How many CSS pixels one unit of the panel takes. */
export const scaleOf = ({ box, window }: Placed) =>
  Math.min(box.width / window.width, box.height / window.height);

/** The screen position of the panel's point (0, 0). */
function origin(placed: Placed) {
  const { box, window } = placed;
  const scale = scaleOf(placed);
  return {
    scale,
    x: box.left + (box.width - window.width * scale) / 2 - window.x * scale,
    y: box.top + (box.height - window.height * scale) / 2 - window.y * scale,
  };
}

/** The window that shows a whole panel, with any piece that sticks out of it. */
export function extent({ width, height, pieces }: Panel): Window {
  let [left, top, right, bottom] = [0, 0, width, height];
  for (const { at, size } of pieces) {
    left = Math.min(left, at.x - size / 2);
    top = Math.min(top, at.y - size / 2);
    right = Math.max(right, at.x + size / 2);
    bottom = Math.max(bottom, at.y + size / 2);
  }
  return { x: left, y: top, width: right - left, height: bottom - top };
}

export function screenOf(placed: Placed[], panel: number, at: Pos): Pos | null {
  const found = placed.find((each) => each.panel === panel);
  if (!found) return null;
  const { x, y, scale } = origin(found);
  return { x: x + at.x * scale, y: y + at.y * scale };
}

/** A screen position in the units of one panel, whether or not it is inside it. */
export function within(placed: Placed, point: Pos): Pos {
  const { x, y, scale } = origin(placed);
  return { x: (point.x - x) / scale, y: (point.y - y) / scale };
}

export function locate(placed: Placed[], point: Pos): { panel: number; at: Pos } | null {
  const found = placed.find(
    ({ box }) =>
      point.x >= box.left &&
      point.x <= box.left + box.width &&
      point.y >= box.top &&
      point.y <= box.top + box.height,
  );
  return found ? { panel: found.panel, at: within(found, point) } : null;
}
