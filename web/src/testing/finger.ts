/** Touching the page from a point on the screen, as a finger does. */
import type { Pos } from '../engine/protocol.ts';
import { locate, screenOf, type Placed } from '../paint/coords.ts';
import { measure } from '../screens/Boards.tsx';

/** How far a point may turn back from the position that it stands for, in units of the panel. */
const CLOSE = 0.5;

export const isClose = (a: Pos, b: Pos) => Math.hypot(a.x - b.x, a.y - b.y) <= CLOSE;

/** Whether the screen point of a position turns back into the same panel and position. */
export function turnsBack(placed: Placed[], panel: number, at: Pos): boolean {
  const point = screenOf(placed, panel, at);
  const found = point && locate(placed, point);
  return !!found && found.panel === panel && isClose(found.at, at);
}

const svgOf = (table: Element, panel: number) =>
  table.querySelector<SVGSVGElement>(`svg[data-panel="${panel}"]`);

/** The position of a panel that the browser shows at a point of the screen. */
export function shownAt(table: Element, panel: number, { x, y }: Pos): Pos | null {
  const matrix = svgOf(table, panel)?.getScreenCTM();
  return matrix ? new DOMPoint(x, y).matrixTransform(matrix.inverse()) : null;
}

/** What takes the fingers of a panel. */
const holderOf = (table: Element, panel: number) =>
  panel === 0 ? table.querySelector('.surface') : svgOf(table, panel)?.closest('.hand');

export interface Reached {
  point: Pos;
  /** What is under the finger. */
  target: Element;
}

/**
 * Brings a point onto the screen, scrolling to it as a player would if it is out of sight or
 * covered. Nothing if what is there does not belong to `holder`.
 */
function bring(where: () => Pos | null, holder: Element | null | undefined): Reached | null {
  const find = () => {
    const point = where();
    if (!point) return null;
    const target = document.elementFromPoint(point.x, point.y);
    return { point, target: target && holder?.contains(target) ? target : null };
  };
  let found = find();
  // The middle of the screen first, then higher and lower, clear of what stays at its edges.
  for (const height of [0.5, 0.3, 0.15, 0.7]) {
    if (!found || found.target) break;
    scrollBy({ top: found.point.y - innerHeight * height, left: 0, behavior: 'instant' });
    scrollBy({ left: found.point.x - innerWidth / 2, top: 0, behavior: 'instant' });
    found = find();
  }
  return found?.target ? { point: found.point, target: found.target } : null;
}

/** The point of a position on the screen, or nothing if it cannot be brought there. */
export const reach = (table: Element, panel: number, at: Pos): Reached | null =>
  bring(() => screenOf(measure(table), panel, at), holderOf(table, panel));

/** The middle, sides and corners of a panel, just inside it, as parts of its width and height. */
const POINTS = [0.5, 0.02, 0.98].flatMap((x) => [0.5, 0.02, 0.98].map((y) => [x, y] as const));

/** Whether a panel can be scrolled to and has nothing over it. */
export function isInSight(table: Element, panel: number): boolean {
  const svg = svgOf(table, panel);
  if (!svg) return false;
  const { x, y, width, height } = svg.viewBox.baseVal;
  return POINTS.every(([across, down]) => {
    const at = new DOMPoint(x + width * across, y + height * down);
    const there = () => at.matrixTransform(svg.getScreenCTM() ?? undefined);
    return bring(there, holderOf(table, panel)) !== null;
  });
}

let pointer = 1;

/** A finger that goes down and up in one place. */
export function tap({ point, target }: Reached): void {
  const finger = {
    bubbles: true,
    cancelable: true,
    pointerId: ++pointer,
    pointerType: 'touch',
    isPrimary: true,
    button: 0,
    clientX: point.x,
    clientY: point.y,
  };
  target.dispatchEvent(new PointerEvent('pointerdown', finger));
  target.dispatchEvent(new PointerEvent('pointerup', finger));
}

/** Presses a button in its middle. Says whether a finger can get there. */
export function press(button: HTMLElement): boolean {
  // It may be in a list that scrolls by itself.
  button.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'instant' });
  const middle = () => {
    const { left, top, width, height } = button.getBoundingClientRect();
    return { x: left + width / 2, y: top + height / 2 };
  };
  if (!bring(middle, button)) return false;
  button.click();
  return true;
}
