/** Paints the shapes of a scene. The same code paints boards, pieces and the library. */
import { Fragment } from 'preact';
import { useMemo } from 'preact/hooks';

import type { Night, Shape } from '../engine/protocol.ts';
import { colour, pathLook } from './ink.ts';

/** Text is set large and then scaled, because browsers round very small letters. */
const LARGE = 100;

function One({
  shape,
  upright,
  night,
}: {
  shape: Shape;
  upright: number;
  night: Night | undefined;
}) {
  if ('path' in shape) return <path d={shape.path} {...pathLook(shape, night)} />;
  const { at, size, ink, rim, bold, text } = shape;
  const turn = upright ? ` rotate(${-upright})` : '';
  return (
    <text
      transform={`translate(${at.x} ${at.y})${turn} scale(${size / LARGE})`}
      font-size={LARGE}
      dy="0.36em"
      text-anchor="middle"
      font-weight={bold ? 700 : 400}
      stroke-width={rim ? LARGE * 0.18 : undefined}
      stroke-linejoin={rim ? 'round' : undefined}
      paint-order="stroke"
      style={{ fill: colour(ink, night), stroke: rim ? colour(rim, night) : 'none' }}
    >
      {text}
    </text>
  );
}

/** A list of shapes. It is only worked through again when it is another list or another time of day. */
export function Shapes({
  shapes,
  upright = 0,
  night,
  grained,
  body,
}: {
  shapes: Shape[];
  upright?: number;
  /** The colours by night, if it is night. */
  night?: Night | undefined;
  /** The numbers of the shapes that are of wood by night. */
  grained?: number[] | undefined;
  /** The number of the shape that light falls on. */
  body?: number | undefined;
}) {
  const painted = useMemo(
    () =>
      shapes.map((shape, at) => {
        const finish = at === body ? 'light' : night && grained?.includes(at) ? 'grain' : null;
        return (
          <Fragment key={at}>
            <One shape={shape} upright={upright} night={night} />
            {finish && 'path' in shape && (
              <path d={shape.path} class={finish} fill={`url(#${finish})`} />
            )}
          </Fragment>
        );
      }),
    [shapes, upright, night, body],
  );
  return <>{painted}</>;
}

/** The lines of a plank, always the same ones. */
const GRAIN = Array.from({ length: 64 }, (_, at) => {
  const y = at * 6.3 + ((at * 37) % 5);
  const bend = ((at * 23) % 9) - 4;
  return {
    d: `M0 ${y}C70 ${y + bend} 130 ${y - bend} 200 ${y}S330 ${y + bend} 400 ${y - bend / 2}`,
    width: 0.7 + ((at * 11) % 7) / 3,
    opacity: 0.07 + ((at * 13) % 8) / 55,
  };
});

/** What `Shapes` paints with besides colours. It has to be on the page once. */
export const Finishes = () => (
  <svg class="finishes" width="0" height="0" aria-hidden="true" focusable="false">
    <defs>
      <pattern
        id="grain"
        patternUnits="objectBoundingBox"
        width="1"
        height="1"
        viewBox="0 0 400 400"
        preserveAspectRatio="none"
      >
        {GRAIN.map(({ d, width, opacity }) => (
          <path key={d} d={d} stroke-width={width} stroke-opacity={opacity} />
        ))}
      </pattern>
      <radialGradient id="light" cx="0.36" cy="0.28" r="0.85">
        <stop offset="0" stop-color="#ffffff" stop-opacity="0.34" />
        <stop offset="0.52" stop-color="#ffffff" stop-opacity="0" />
        <stop offset="0.52" stop-color="#1b1330" stop-opacity="0" />
        <stop offset="1" stop-color="#1b1330" stop-opacity="0.24" />
      </radialGradient>
    </defs>
  </svg>
);
