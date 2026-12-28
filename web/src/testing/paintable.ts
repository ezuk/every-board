/** Whether the app can paint a scene, and has painted it, by the rules of `docs/TESTING.md`. */
import type { Pos, Scene, Shape, Sprite } from '../engine/protocol.ts';

const NUMBER = String.raw`-?\d+(?:\.\d+)?`;
/** So many positions, each of two numbers. */
const positions = (many: number) =>
  Array<string>(2 * many)
    .fill(NUMBER)
    .join(' ');
/** The outlines that the engine writes: `M`, `L`, `Q`, `C` and `Z`, without relative positions. */
const OUTLINE = new RegExp(
  `^M${positions(1)}(?:[ML]${positions(1)}|Q${positions(2)}|C${positions(3)}|Z)*$`,
);
const COLOUR = /^#([0-9a-f]{6}|[0-9a-f]{8})$/i;

const isPlace = ({ x, y }: Pos) => Number.isFinite(x) && Number.isFinite(y);
const isSize = (value: number) => Number.isFinite(value) && value > 0;
const isWidth = (value: number) => Number.isFinite(value) && value >= 0;

/** What has been sent in one session, and is needed to paint what comes next. */
export class Painter {
  #drawings = new Map<string, Shape[]>();
  #backdrops = new Map<number, Shape[]>();
  #scene: Scene | undefined;
  #isRole: (ink: string) => boolean;

  /** `isRole` says whether the app has a colour for a role. */
  constructor(isRole: (ink: string) => boolean) {
    this.#isRole = isRole;
  }

  /** Takes in a scene and says what cannot be painted, or nothing. */
  problem(scene: Scene): string {
    this.#scene = scene;
    if (scene.complete) {
      this.#drawings.clear();
      this.#backdrops.clear();
    }
    let found = '';
    for (const { name, shapes } of scene.drawings) {
      this.#drawings.set(name, shapes);
      found ||= this.#shapes(shapes, `the drawing "${name}"`);
    }
    if (!scene.panels.length) return 'there is nothing to paint';
    scene.panels.forEach((panel, number) => {
      const where = `panel ${number}`;
      if (!isSize(panel.width) || !isSize(panel.height)) found ||= `${where} has no size`;
      if (panel.backdrop) this.#backdrops.set(number, panel.backdrop);
      if (!this.#backdrops.has(number)) found ||= `${where} has no backdrop`;
      for (const shapes of [panel.backdrop ?? [], panel.under, panel.over]) {
        found ||= this.#shapes(shapes, where);
      }
      for (const { drawing, at, size, turn = 0, from } of panel.pieces) {
        if (!this.#drawings.has(drawing)) found ||= `there is no drawing "${drawing}"`;
        const stands = isPlace(at) && isSize(size) && Number.isFinite(turn);
        if (!stands || (from && !isPlace(from.at))) found ||= `the piece "${drawing}" is nowhere`;
      }
      const lost = panel.spots.some(
        ({ at, reach, label }) => !isPlace(at) || !Number.isFinite(reach) || !label,
      );
      if (lost) found ||= `a spot of ${where} has no place or label`;
    });
    return found;
  }

  /** Says what of the last scene is not in the page as the scene has it, or nothing. */
  unpainted(page: ParentNode): string {
    const panels = this.#scene?.panels ?? [];
    if (page.querySelectorAll('svg[data-panel]').length !== panels.length) {
      return 'not every panel is on the screen';
    }
    for (const [number, panel] of panels.entries()) {
      const svg = page.querySelector<SVGSVGElement>(`svg[data-panel="${number}"]`);
      const ground = svg?.getScreenCTM();
      if (!svg || !ground || !isShown(svg)) return `panel ${number} is not on the screen`;
      const shapes = [this.#backdrops.get(number) ?? [], panel.under, panel.over].flat();
      if (!arePainted(svg.querySelectorAll(':scope > path, :scope > text'), shapes, ground)) {
        return `not every shape of panel ${number} is painted`;
      }
      const pieces = svg.querySelectorAll(':scope > g[data-piece]');
      if (pieces.length !== panel.pieces.length) {
        return `not every piece of panel ${number} is painted`;
      }
      const wrong = panel.pieces.find((piece, at) => {
        const drawn = pieces[at]?.firstElementChild;
        const drawing = this.#drawings.get(piece.drawing) ?? [];
        return !(
          drawn instanceof SVGGraphicsElement &&
          arePainted(drawn.children, drawing) &&
          stands(drawn, piece, ground)
        );
      });
      if (wrong) return `the piece "${wrong.drawing}" of panel ${number} is not painted as it is`;
    }
    return '';
  }

  #colour = (ink: string | undefined) =>
    ink === undefined || (ink.startsWith('#') ? COLOUR.test(ink) : this.#isRole(ink));

  #shapes(shapes: Shape[], where: string): string {
    for (const shape of shapes) {
      let inks: (string | undefined)[];
      if ('path' in shape) {
        if (!OUTLINE.test(shape.path)) return `an outline of ${where} cannot be read`;
        if (shape.stroke && !isWidth(shape.stroke.width)) return `a line of ${where} has no width`;
        inks = [shape.fill, shape.stroke?.ink];
      } else {
        if (!isPlace(shape.at) || !isSize(shape.size)) return `a text of ${where} is nowhere`;
        inks = [shape.ink, shape.rim];
      }
      const unknown = inks.find((ink) => !this.#colour(ink));
      if (unknown !== undefined) return `${where} has the unknown colour "${unknown}"`;
    }
    return '';
  }
}

const SEEN = { opacityProperty: true, visibilityProperty: true };

function isShown(svg: Element): boolean {
  const { width, height } = svg.getBoundingClientRect();
  return width > 0 && height > 0 && svg.checkVisibility(SEEN);
}

/** How far the browser may place something from where it should be, in CSS pixels. */
const NEAR = 0.5;

const isNear = (matrix: DOMMatrix, { x, y }: DOMPoint) =>
  Math.hypot(matrix.e - x, matrix.f - y) <= NEAR;

/**
 * Whether elements are these shapes, in this order. The place of a text is checked if the matrix
 * of its panel is given.
 */
function arePainted(found: ArrayLike<Element>, shapes: Shape[], ground?: DOMMatrix): boolean {
  return (
    found.length === shapes.length &&
    shapes.every((shape, number) => {
      const element = found[number];
      if ('path' in shape) return element?.getAttribute('d') === shape.path;
      if (!(element instanceof SVGTextElement) || element.textContent !== shape.text) return false;
      const matrix = ground && element.getScreenCTM();
      return (
        !matrix || isNear(matrix, new DOMPoint(shape.at.x, shape.at.y).matrixTransform(ground))
      );
    })
  );
}

/** Whether the browser paints a piece at its place, in its size and turned as it should be. */
function stands(drawn: SVGGraphicsElement, piece: Sprite, ground: DOMMatrix): boolean {
  const { at, size, turn = 0 } = piece;
  const matrix = drawn.getScreenCTM();
  if (!matrix) return false;
  const wanted = ground.translate(at.x, at.y).rotate(turn).scale(size);
  // A drawing is one unit large, so these are the pixels by which its edges are off.
  return (
    isNear(matrix, new DOMPoint(wanted.e, wanted.f)) &&
    Math.hypot(matrix.a - wanted.a, matrix.b - wanted.b) <= NEAR
  );
}
