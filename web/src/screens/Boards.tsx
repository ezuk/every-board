/**
 * The panels of a game on the table, and everything that is done with them: touching, zooming,
 * the keyboard and sliding pieces.
 */
import type { ComponentChildren, RefObject } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';

import type { Panel, Pos, Scene } from '../engine/protocol.ts';
import { extent, locate, within, type Placed, type Window } from '../paint/coords.ts';
import { PanelArt } from '../paint/Panel.tsx';
import { slide } from '../paint/slide.ts';
import {
  fingerOn,
  nearest,
  screenPoints,
  spotOf,
  towards,
  usable,
  usableAt,
  type Direction,
  type Usable,
} from '../paint/spots.ts';
import { dragged, frame, inBox, inside, whole, windowOf, zoomAt } from '../paint/zoom.ts';
import type { Board, Size, Zoom } from '../paint/zoom.ts';

/** Where the panels are on the screen now. */
export function measure(root: ParentNode): Placed[] {
  return [...root.querySelectorAll<SVGSVGElement>('svg[data-panel]')].map((svg) => {
    const { left, top, width, height } = svg.getBoundingClientRect();
    const { x, y, width: across, height: down } = svg.viewBox.baseVal;
    return {
      panel: Number(svg.dataset.panel),
      box: { left, top, width, height },
      window: { x, y, width: across, height: down },
    };
  });
}

export interface Play {
  touch: (panel: number, at: Pos, reach: number) => void;
  pick: (panel: number, spot: number) => void;
}

type Holder = RefObject<HTMLDivElement | null>;

/** Where the panels are, seen from the element that holds the board. */
const measureAround = (holder: Holder) => {
  const root = holder.current?.closest('.table');
  return root ? measure(root) : [];
};

const point = (event: { clientX: number; clientY: number }): Pos => ({
  x: event.clientX,
  y: event.clientY,
});

/** The size of an element, whenever it changes. */
function useSize(holder: Holder): Size {
  const [size, setSize] = useState<Size>({ width: 0, height: 0 });
  useLayoutEffect(() => {
    const element = holder.current;
    if (!element) return;
    const read = () => setSize({ width: element.clientWidth, height: element.clientHeight });
    // At once, so that the table never appears without its board.
    read();
    const observer = new ResizeObserver(read);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  return size;
}

/** Looking closer at the board, by wheel or fingers. */
function useZoom(holder: Holder, board: Board) {
  const [zoom, setZoom] = useState<Zoom | null>(null);
  const box = useSize(holder);
  const size = inBox(board, box);
  const room = frame(size, box);
  const now = inside(size, room, zoom ?? whole(size));
  const boardOnScreen = () => measureAround(holder).find(({ panel }) => panel === 0);

  useEffect(() => {
    const element = holder.current;
    if (!element) return;
    const wheel = (event: WheelEvent) => {
      const placed = boardOnScreen();
      const factor = Math.exp(-event.deltaY * (event.ctrlKey ? 0.01 : 0.002));
      if (!placed || (now.by === 1 && factor <= 1)) return;
      event.preventDefault();
      setZoom(zoomAt(size, room, now, factor, within(placed, point(event))));
    };
    element.addEventListener('wheel', wheel, { passive: false });
    return () => element.removeEventListener('wheel', wheel);
  });

  return {
    /** Whether the board has a size yet. */
    ready: box.width > 0,
    closer: now.by > 1,
    window: windowOf(room, now),
    reset: () => setZoom(null),
    /** Brings a point of the board into the middle, if only a part of it is shown. */
    show: (at: Pos) => now.by > 1 && setZoom(inside(size, room, { by: now.by, ...at })),
    /** Follows fingers from where they were to where they are. */
    drag: (from: Pos[], to: Pos[]) => {
      const placed = boardOnScreen();
      if (placed) setZoom(dragged(size, room, now, placed, from, to));
    },
  };
}

/** How far a finger may move and still touch, in CSS pixels. */
const SLIP = 8;
/** How soon after another a touch makes a double one, in milliseconds. */
const DOUBLE = 300;

/** Keeps the moves of a pointer coming here. A pointer that has already left cannot be captured. */
function capture({ currentTarget, pointerId }: PointerEvent) {
  try {
    (currentTarget as Element).setPointerCapture(pointerId);
  } catch {
    // Its end still arrives.
  }
}

/** Tells touches from fingers that move and zoom. Only the board can be moved. */
function useFingers(
  closer: boolean,
  drag: (from: Pos[], to: Pos[]) => void,
  tap: (at: Pos, isDouble: boolean) => void,
) {
  const pointers = useRef(new Map<number, Pos>()).current;
  const gesture = useRef({ start: { x: 0, y: 0 }, moved: false }).current;
  const tapped = useRef(-DOUBLE);
  return (isBoard: boolean) => ({
    onPointerDown: (event: PointerEvent) => {
      if (event.button > 0) return;
      // The first finger of a new touch: whatever is left of an older one is over.
      if (event.isPrimary) pointers.clear();
      capture(event);
      pointers.set(event.pointerId, point(event));
      if (pointers.size === 1) Object.assign(gesture, { start: point(event), moved: false });
      else gesture.moved = true;
    },
    onPointerMove: (event: PointerEvent) => {
      if (!pointers.has(event.pointerId)) return;
      const { x, y } = gesture.start;
      if (Math.hypot(event.clientX - x, event.clientY - y) > SLIP) gesture.moved = true;
      if (!isBoard || !gesture.moved || (pointers.size === 1 && !closer)) return;
      const from = [...pointers.values()].slice(0, 2);
      pointers.set(event.pointerId, point(event));
      drag(from, [...pointers.values()].slice(0, 2));
    },
    onPointerUp: (event: PointerEvent) => {
      if (!pointers.delete(event.pointerId) || pointers.size || gesture.moved) return;
      const now = performance.now();
      tap(point(event), now - tapped.current < DOUBLE);
      tapped.current = now;
    },
    onPointerCancel: (event: PointerEvent) => pointers.delete(event.pointerId),
  });
}

const ARROWS: Record<string, Direction> = {
  ArrowUp: 'up',
  ArrowDown: 'down',
  ArrowLeft: 'left',
  ArrowRight: 'right',
};

/** The place that the keyboard is on, and what the keys do. */
function useKeyboard(
  scene: Scene,
  places: Usable[],
  holder: Holder,
  play: Play | undefined,
  show: (at: Pos) => void,
) {
  const [cursor, setCursor] = useState<{ panel: number; at: Pos } | null>(null);
  /** Whether the player is using the keyboard, so that the place is marked. */
  const [used, setUsed] = useState(false);
  const current = cursor ? nearest(scene, places, cursor.panel, cursor.at) : places[0];

  const goTo = (place: Usable) => {
    const spot = spotOf(scene, place);
    if (!spot) return;
    setCursor({ panel: place.panel, at: spot.at });
    if (place.panel === 0) show(spot.at);
    // A hand of a long table may be out of sight.
    document.getElementById(nameOf(place))?.scrollIntoView({ block: 'nearest' });
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (!play || !current) return;
    const direction = ARROWS[event.key];
    if (direction) {
      const points = screenPoints(scene, measureAround(holder), places);
      goTo(places[towards(points, places.indexOf(current), direction)] ?? current);
    } else if (event.key === 'Enter' || event.key === ' ') {
      goTo(current);
      play.pick(current.panel, current.spot);
    } else if (event.key === 'Escape') {
      // Touching far from every place lets go of what was picked.
      if (places.some((place) => spotOf(scene, place)?.use === 'picked')) {
        play.touch(0, { x: -1000, y: -1000 }, 0);
      }
    } else return;
    setUsed(true);
    event.preventDefault();
  };
  return { current, used, setUsed, onKeyDown };
}

const nameOf = ({ panel, spot }: Usable) => `spot-${panel}-${spot}`;

/** Which side of the board a panel is on: the first player's below, shared ones between. */
function sideOf({ owner, kind }: Panel): 'others' | 'shared' | 'mine' {
  if (owner === 1) return 'mine';
  return kind === 'dice' || owner === 0 || owner > 16 ? 'shared' : 'others';
}

export function Boards({
  scene,
  revision,
  hints,
  animate,
  play,
  zoomed,
  wholeBoard,
}: {
  scene: Scene;
  revision: number;
  hints: boolean;
  animate: boolean;
  /** Left out while nothing can be touched. */
  play?: Play | undefined;
  zoomed: (zoomed: boolean) => void;
  /** Goes up when the whole board is asked for. */
  wholeBoard: number;
}) {
  const board = scene.panels[0];
  const holder = useRef<HTMLDivElement>(null);
  const { width = 1, height = 1 } = board ?? {};
  const zoom = useZoom(holder, { width, height, zoom: scene.zoom });
  const { closer, window, ready } = zoom;
  const places = play ? usable(scene) : [];
  /** The places outside the board, which the keyboard and screen readers reach from it. */
  const owned = places.flatMap((place) => (place.panel > 0 ? [nameOf(place)] : [])).join(' ');
  const keyboard = useKeyboard(scene, places, holder, play, zoom.show);

  // Whoever plays by keyboard starts on the board, and comes back to it from a button that is gone.
  useEffect(() => {
    if (!document.activeElement?.matches('body *:not(:disabled)'))
      holder.current?.focus({ preventScroll: true });
  }, [revision]);
  useEffect(() => zoomed(closer), [closer]);
  useEffect(() => zoom.reset(), [wholeBoard]);

  const slid = useRef(-1);
  useLayoutEffect(() => {
    if (!ready || slid.current === revision) return;
    slid.current = revision;
    const root = holder.current?.closest('.table');
    if (root && animate) slide(root, scene, measure(root));
  }, [revision, ready]);

  const tap = (at: Pos, isDouble: boolean) => {
    const placed = measureAround(holder);
    const found = locate(placed, at);
    const here = placed.find(({ panel }) => panel === found?.panel);
    if (!found || !here) return;
    if (isDouble && closer && found.panel === 0 && !usableAt(scene, here, at)) {
      zoom.reset();
      return;
    }
    play?.touch(found.panel, found.at, fingerOn(here));
  };
  const fingers = useFingers(closer, zoom.drag, tap);

  const art = (panel: Panel, number: number, shown: Window) => (
    <PanelArt
      panel={panel}
      drawings={scene.drawings}
      night={scene.night}
      window={shown}
      hints={hints}
      number={number}
      clip={number === 0 && closer}
      cursor={
        keyboard.used && keyboard.current?.panel === number
          ? spotOf(scene, keyboard.current)
          : undefined
      }
    />
  );

  const options = (number: number, shown: Window) =>
    places
      .filter(({ panel }) => panel === number)
      .map((place) => (
        <Option
          key={nameOf(place)}
          scene={scene}
          place={place}
          window={shown}
          pick={() => play?.pick(place.panel, place.spot)}
        />
      ));

  const beside = (side: ReturnType<typeof sideOf>): ComponentChildren =>
    scene.panels.map((panel, number) => {
      if (number === 0 || sideOf(panel) !== side) return null;
      // Tall stacks reach above their tray.
      const all = extent(panel);
      const ratio = all.width / all.height;
      return (
        <div
          key={number}
          class="hand"
          style={{ aspectRatio: String(ratio), '--ratio': ratio, '--units': all.width }}
          {...fingers(false)}
        >
          {art(panel, number, all)}
          {options(number, all)}
        </div>
      );
    });

  return (
    <>
      <div class="hands others">{beside('others')}</div>
      <div
        class="board"
        ref={holder}
        tabIndex={0}
        role={places.length ? 'listbox' : 'group'}
        aria-label="Board"
        aria-owns={owned || undefined}
        aria-activedescendant={keyboard.current && nameOf(keyboard.current)}
        onKeyDown={keyboard.onKeyDown}
        onPointerDown={() => keyboard.setUsed(false)}
        onFocus={(event) => keyboard.setUsed(event.currentTarget.matches(':focus-visible'))}
        onBlur={() => keyboard.setUsed(false)}
      >
        <div class="surface" {...fingers(true)}>
          {board && ready && art(board, 0, window)}
        </div>
        {options(0, window)}
      </div>
      <div class="hands shared">{beside('shared')}</div>
      <div class="hands mine">{beside('mine')}</div>
    </>
  );
}

/** A usable place for screen readers, over the panel that it is on. */
function Option({
  scene,
  place,
  window,
  pick,
}: {
  scene: Scene;
  place: Usable;
  window: Window;
  pick: () => void;
}) {
  const spot = spotOf(scene, place);
  if (!spot) return null;
  const { at, label, use } = spot;
  return (
    <div
      id={nameOf(place)}
      class="option"
      role="option"
      aria-selected={use === 'picked'}
      data-use={use}
      style={{
        left: `${((at.x - window.x) / window.width) * 100}%`,
        top: `${((at.y - window.y) / window.height) * 100}%`,
      }}
      onClick={pick}
    >
      {place.panel === 0 ? label : `${scene.panels[place.panel]?.label ?? ''}: ${label}`}
    </div>
  );
}
