/** A picture of a board, for the library. */
import { useMemo } from 'preact/hooks';

import { dark } from '../app/settings.ts';
import { useStore } from '../app/store.ts';
import type { Night, Picture, Shape } from '../engine/protocol.ts';
import { shaded } from './ink.ts';
import { lift, SIDE } from './Lying.tsx';
import { cornerOf } from './Panel.tsx';
import { Shapes } from './Shapes.tsx';

/** The pieces of a picture with their sides, which a board on a table shows. */
function Standing({
  shapes,
  height,
  night,
}: {
  shapes: Shape[];
  height: number;
  night: Night | undefined;
}) {
  const [sides, shade] = useMemo(
    () => [shapes.filter((shape) => 'path' in shape), shaded(shapes, night)],
    [shapes, night],
  );
  return (
    <>
      {SIDE.map((part) => (
        <g key={part} transform={lift(part * height)}>
          <Shapes shapes={sides} night={shade} />
        </g>
      ))}
      <g transform={lift(height)}>
        <Shapes shapes={shapes} night={night} />
      </g>
    </>
  );
}

/** `lying` says that it is seen from the side, where pieces have some height. */
export function PictureArt({ of, lying }: { of: Picture; lying?: boolean }) {
  const isDark = useStore(dark);
  const night = isDark ? of.night : undefined;
  const raised = lying ? of.raised : undefined;
  const [below, pieces, above] = useMemo(() => {
    if (!raised) return [of.shapes, [], []];
    const end = raised.first + raised.count;
    return [
      of.shapes.slice(0, raised.first),
      of.shapes.slice(raised.first, end),
      of.shapes.slice(end),
    ];
  }, [of, raised]);
  return (
    <svg viewBox={`0 0 ${of.width} ${of.height}`} aria-hidden="true" focusable="false">
      {of.bare && <rect class="bare" width={of.width} height={of.height} rx={cornerOf(of)} />}
      <Shapes shapes={below} night={night} grained={of.grained} />
      {raised && <Standing shapes={pieces} height={raised.height} night={night} />}
      <Shapes shapes={above} night={night} />
    </svg>
  );
}
