/** How shapes of a scene are written as SVG. */
import type { Night, Shape } from '../engine/protocol.ts';

/** A colour of the game, by night if that is given, and a role as the colour the styles give it. */
export const colour = (ink: string, night?: Night) =>
  ink.startsWith('#') ? (night?.[ink] ?? ink) : `var(--role-${ink})`;

/** How much of the light reaches the side of a piece. */
const SHADE = 0.62;

const darker = (hex: string) =>
  '#' +
  [1, 3, 5]
    .map((at) => Math.round(parseInt(hex.slice(at, at + 2), 16) * SHADE))
    .map((part) => part.toString(16).padStart(2, '0'))
    .join('') +
  hex.slice(7);

/** What the colours of some shapes are on the side of a piece, by day or by night. */
export const shaded = (shapes: Shape[], night?: Night): Night =>
  Object.fromEntries(
    shapes
      .flatMap((shape) => ('path' in shape ? [shape.fill, shape.stroke?.ink] : []))
      .flatMap((ink) => (ink?.startsWith('#') ? [[ink, darker(colour(ink, night))] as const] : [])),
  );

export function pathLook({ fill, stroke }: Extract<Shape, { path: string }>, night?: Night) {
  const width = stroke?.width ?? 0;
  const dashes =
    stroke?.dash === 'dashed'
      ? `${3 * width} ${3 * width}`
      : stroke?.dash === 'dotted'
        ? `0 ${2.5 * width}`
        : undefined;
  return {
    style: {
      fill: fill ? colour(fill, night) : 'none',
      stroke: stroke ? colour(stroke.ink, night) : 'none',
    },
    'stroke-width': stroke ? width : undefined,
    'stroke-linecap': stroke ? ('round' as const) : undefined,
    'stroke-linejoin': stroke ? ('round' as const) : undefined,
    'stroke-dasharray': dashes,
  };
}

/** The roles of the marks that only show what could be done. */
const HINTS = ['target', 'taken', 'edge'];

/** Whether a shape only shows what could be done. */
export const isHint = (shape: Shape) =>
  'path' in shape && [shape.fill, shape.stroke?.ink].some((ink) => ink && HINTS.includes(ink));
