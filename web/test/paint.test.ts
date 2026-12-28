import assert from 'node:assert/strict';
import test from 'node:test';

import type { Scene, Spot } from '../src/engine/protocol.ts';
import { complete, nothingKept } from '../src/engine/scene.ts';
import { extent, locate, screenOf, type Placed } from '../src/paint/coords.ts';
import { colour, isHint, pathLook } from '../src/paint/ink.ts';
import { fingerOn, nearest, towards, usable, usableAt } from '../src/paint/spots.ts';
import { dragged, frame, inBox, inside, whole, windowOf, zoomAt } from '../src/paint/zoom.ts';

const placed: Placed[] = [
  {
    panel: 0,
    box: { left: 10, top: 20, width: 400, height: 200 },
    window: { x: 0, y: 0, width: 100, height: 100 },
  },
  {
    panel: 1,
    box: { left: 0, top: 300, width: 100, height: 20 },
    window: { x: 0, y: 0, width: 50, height: 10 },
  },
];

test('a position on the screen and on a panel are inverse to each other', () => {
  for (const [panel, at] of [
    [0, { x: 0, y: 0 }],
    [0, { x: 37.5, y: 99 }],
    [1, { x: 49, y: 1 }],
  ] as const) {
    const point = screenOf(placed, panel, at);
    assert.ok(point);
    assert.deepEqual(locate(placed, point), { panel, at });
  }
  // The panel is centred in a box of another shape.
  assert.deepEqual(screenOf(placed, 0, { x: 0, y: 0 }), { x: 110, y: 20 });
  assert.equal(locate(placed, { x: 5, y: 5 }), null);
});

const spot = (x: number, y: number, use: Spot['use'], reach = 1): Spot => ({
  at: { x, y },
  reach,
  label: `${x},${y}`,
  use,
});

const scene = (spots: Spot[]): Scene => ({
  complete: true,
  zoom: 4,
  drawings: [],
  panels: [
    {
      kind: 'board',
      owner: 0,
      label: 'Board',
      width: 100,
      height: 100,
      under: [],
      pieces: [],
      over: [],
      spots,
    },
  ],
});

test('a finger is near a small usable place, but not near one that does nothing', () => {
  const spots = [spot(50, 50, 'open'), spot(53, 50, 'none')];
  const [board] = placed;
  assert.ok(board);
  // Two CSS pixels per unit.
  const at = (x: number, y: number) => screenOf(placed, 0, { x, y }) ?? { x: 0, y: 0 };
  assert.equal(fingerOn(board), 11);
  const points = [at(53, 50), at(50.5, 50), at(90, 90)];
  assert.deepEqual(
    points.map((point) => usableAt(scene(spots), board, point)),
    [true, true, false],
  );
});

test('the keyboard stays near where it was when the places change', () => {
  const shown = scene([spot(10, 10, 'open'), spot(80, 80, 'open'), spot(82, 80, 'none')]);
  const places = usable(shown);
  assert.deepEqual(nearest(shown, places, 0, { x: 90, y: 90 }), { panel: 0, spot: 1 });
  assert.deepEqual(nearest(shown, places, 3, { x: 90, y: 90 }), { panel: 0, spot: 0 });
  assert.equal(nearest(shown, [], 0, { x: 0, y: 0 }), undefined);
});

test('arrows go to the nearest point in their direction', () => {
  const points = [
    { x: 0, y: 0 },
    { x: 10, y: 0 },
    { x: 11, y: 9 },
    { x: 0, y: 10 },
  ];
  assert.equal(towards(points, 0, 'right'), 1);
  assert.equal(towards(points, 0, 'down'), 3);
  assert.equal(towards(points, 0, 'left'), 0);
  assert.equal(towards(points, 2, 'up'), 1);
});

test('only places that do something are usable', () => {
  const found = usable(scene([spot(0, 0, 'none'), spot(1, 1, 'picked'), spot(2, 2, 'instead')]));
  assert.deepEqual(found, [
    { panel: 0, spot: 1 },
    { panel: 0, spot: 2 },
  ]);
});

test('zooming keeps the point under the finger and never leaves the panel', () => {
  const size = { width: 100, height: 100, zoom: 4 };
  const room = frame(size, { width: 400, height: 200 });
  assert.deepEqual(room, { width: 200, height: 100 });
  const closer = zoomAt(size, room, whole(size), 4, { x: 40, y: 40 });
  const shown = windowOf(room, closer);
  assert.equal(closer.by, 4);
  assert.equal((40 - shown.x) / shown.width, (40 - windowOf(room, whole(size)).x) / room.width);
  const corner = inside(size, room, { by: 4, x: -500, y: 500 });
  assert.deepEqual([corner.x, corner.y], [25, 87.5]);
  assert.equal(inside(size, room, { by: 0.1, x: 0, y: 0 }).by, 1);
  assert.equal(inside(size, room, { by: 99, x: 0, y: 0 }).by, 4);
  assert.equal(zoomAt({ ...size, zoom: 10 }, room, closer, 9, { x: 0, y: 0 }).by, 10);
});

test('a board in a small box can be enlarged further than on a phone', () => {
  const board = { width: 100, height: 100, zoom: 5 };
  const zoom = (width: number, height: number) => inBox(board, { width, height }).zoom;
  assert.equal(zoom(375, 500), 5);
  assert.equal(zoom(1000, 800), 5);
  assert.equal(zoom(700, 250), 7.5);
  assert.equal(zoom(0, 0), 5);
});

test('fingers move and zoom the board under them', () => {
  const size = { width: 100, height: 100, zoom: 4 };
  const [board] = placed;
  assert.ok(board);
  const room = frame(size, board.box);
  const at = { by: 2, x: 50, y: 50 };
  const shown: Placed = { ...board, window: windowOf(room, at) };
  // Four CSS pixels per unit.
  const moved = dragged(size, room, at, shown, [{ x: 100, y: 100 }], [{ x: 100, y: 60 }]);
  assert.deepEqual(moved, { by: 2, x: 50, y: 60 });
  const [a, b] = [
    { x: 200, y: 120 },
    { x: 220, y: 120 },
  ];
  const wider = dragged(
    size,
    room,
    at,
    shown,
    [a, b],
    [
      { x: 190, y: 120 },
      { x: 230, y: 120 },
    ],
  );
  assert.equal(wider.by, 4);
});

test('later scenes get the backdrop and drawings of the first', () => {
  const first = scene([]);
  const [board] = first.panels;
  assert.ok(board);
  board.backdrop = [{ path: 'M0 0Z' }];
  first.drawings = [{ name: 'a', shapes: [] }];
  const kept = complete(first, nothingKept()).kept;
  const later = scene([]);
  later.complete = false;
  later.drawings = [{ name: 'b', shapes: [] }];
  const whole = complete(later, kept).scene;
  assert.deepEqual(whole.panels[0]?.backdrop, board.backdrop);
  assert.deepEqual(
    whole.drawings.map((each) => each.name),
    ['a', 'b'],
  );
  // A new round starts over.
  assert.deepEqual(complete(scene([]), kept).scene.drawings, []);
});

test('roles take the colours of the style, and marks of places to go are hints', () => {
  assert.equal(colour('#102030'), '#102030');
  assert.equal(colour('target'), 'var(--role-target)');
  assert.ok(isHint({ path: 'M0 0Z', fill: 'target', stroke: { ink: 'edge', width: 1 } }));
  for (const ink of ['target', 'taken', 'edge']) {
    assert.ok(isHint({ path: 'M0 0L9 9', stroke: { ink, width: 1 } }), ink);
  }
  assert.ok(!isHint({ path: 'M0 0Z', fill: 'selected' }));
});

test('lines have round ends and corners, because dots are lines without a length', () => {
  const dot = pathLook({ path: 'M5 5h0', stroke: { ink: '#000000', width: 3 } });
  assert.equal(dot['stroke-linecap'], 'round');
  assert.equal(dot['stroke-linejoin'], 'round');
  const filled = pathLook({ path: 'M0 0h9v9z', fill: '#000000' });
  assert.equal(filled['stroke-linecap'], undefined);
});

test('a tray is shown with the stacks that stick out of it', () => {
  const [tray] = scene([]).panels;
  assert.ok(tray);
  tray.pieces = [{ drawing: 'a', at: { x: 50, y: 5 }, size: 30 }];
  assert.deepEqual(extent(tray), { x: 0, y: -10, width: 100, height: 110 });
});
