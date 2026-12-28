/** One panel of a scene: the empty container, marks, pieces and marks over them. */
import { useMemo } from 'preact/hooks';

import { dark } from '../app/settings.ts';
import { useStore } from '../app/store.ts';
import type { Drawing, Night, Panel, Pos, Sprite } from '../engine/protocol.ts';
import type { Window } from './coords.ts';
import { isHint, shaded } from './ink.ts';
import { lift, SIDE, THICK } from './Lying.tsx';
import { Shapes } from './Shapes.tsx';

/** One piece. It is left as it is on the screen for as long as it looks and stands the same. */
function Piece({
  piece,
  drawing,
  night,
}: {
  piece: Sprite;
  drawing: Drawing | undefined;
  night: Night | undefined;
}) {
  const { at, size, turn = 0 } = piece;
  return useMemo(
    () =>
      drawing ? (
        <g transform={`translate(${at.x} ${at.y}) rotate(${turn}) scale(${size})`}>
          <Shapes shapes={drawing.shapes} upright={turn} night={night} body={drawing.body} />
        </g>
      ) : null,
    [drawing, at.x, at.y, size, turn, night],
  );
}

/** Each piece with a name by its place, so that the others stay when one comes or goes. */
function named(pieces: Sprite[]) {
  const seen = new Map<string, number>();
  return pieces.map((piece) => {
    const place = `${piece.at.x} ${piece.at.y}`;
    const above = seen.get(place) ?? 0;
    seen.set(place, above + 1);
    return { key: `${place} ${above}`, piece };
  });
}

/** How round the ground is. A tray of one place is as round as its place. */
export const cornerOf = ({ width, height }: { width: number; height: number }) =>
  Math.min(8, width / 8, height / 8);

export function PanelArt({
  panel,
  drawings,
  night,
  window,
  hints,
  number,
  clip,
  cursor,
  lying,
}: {
  panel: Panel;
  drawings: Drawing[];
  /** The colours of the scene by night. */
  night?: Night | undefined;
  window: Window;
  hints: boolean;
  number: number;
  /** Whether to cut off what is outside the window. Sliding pieces may otherwise leave it. */
  clip: boolean;
  /** Where the keyboard is, if it is on this panel. */
  cursor?: { at: Pos; reach: number } | undefined;
  /** Whether it is seen from the side, where pieces have some height. */
  lying?: boolean;
}) {
  const isDark = useStore(dark);
  const inks = isDark ? night : undefined;
  const known = useMemo(() => new Map(drawings.map((each) => [each.name, each])), [drawings]);
  // What the sides of standing pieces are painted with: no writing, and every colour in the shade.
  const sides = useMemo(() => {
    const flat = drawings.map(({ name, shapes }) => ({
      name,
      shapes: shapes.filter((shape) => 'path' in shape),
    }));
    return {
      drawings: new Map(flat.map((each) => [each.name, each])),
      night: shaded(
        flat.flatMap((each) => each.shapes),
        inks,
      ),
    };
  }, [drawings, inks]);
  const show = (shapes: Panel['under']) =>
    hints ? shapes : shapes.filter((shape) => !isHint(shape));
  const look = {
    viewBox: `${window.x} ${window.y} ${window.width} ${window.height}`,
    overflow: clip ? 'hidden' : 'visible',
    'aria-hidden': 'true',
    focusable: 'false',
  } as const;
  // A board without any large area of its own lies on a sheet.
  const ground = panel.bare ? 'ground bare' : 'ground';
  // The board is a picture of its own, so that it stays as it is while pieces slide over it.
  return (
    <>
      <svg class="base" {...look}>
        <rect class={ground} width={panel.width} height={panel.height} rx={cornerOf(panel)} />
        <Shapes shapes={panel.backdrop ?? []} night={inks} grained={panel.grained} />
      </svg>
      <svg data-panel={number} {...look}>
        <Shapes shapes={show(panel.under)} night={inks} />
        <g class="pieces">
          {lying &&
            SIDE.map((part) =>
              panel.pieces.map((piece, at) => (
                <g key={`${part} ${at}`} transform={lift(part * THICK * piece.size)}>
                  <Piece
                    piece={piece}
                    drawing={sides.drawings.get(piece.drawing)}
                    night={sides.night}
                  />
                </g>
              )),
            )}
          {named(panel.pieces).map(({ key, piece }, at) => (
            <g
              key={key}
              class={piece.from ? 'sliding' : undefined}
              data-piece={at}
              transform={lying ? lift(THICK * piece.size) : undefined}
            >
              <Piece piece={piece} drawing={known.get(piece.drawing)} night={inks} />
            </g>
          ))}
        </g>
        <Shapes shapes={show(panel.over)} night={inks} />
        {cursor && <circle class="cursor" cx={cursor.at.x} cy={cursor.at.y} r={cursor.reach} />}
      </svg>
    </>
  );
}
