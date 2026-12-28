/** A board that lies on a table and is seen from the side, with a thick edge and a shadow. */
import type { ComponentChildren } from 'preact';

/** How far it is turned and how far it leans back, in degrees. */
const TURN = 30;
const LEAN = 50;

const radians = (degrees: number) => (degrees * Math.PI) / 180;

/** The move on the board that goes up on the screen, away from the viewer. */
const UP = { x: Math.sin(radians(TURN)), y: -Math.cos(radians(TURN)) };

/** How thick a piece is, compared with the square of its drawing. */
export const THICK = 0.18;

/** The heights at which the side of a piece is painted, from the board upwards, as parts of its own. */
export const SIDE = Array.from({ length: 10 }, (_, level) => level / 10);

/** The move that lifts something off the board by a height. */
export const lift = (height: number) => `translate(${UP.x * height} ${UP.y * height})`;

/** It is as large as fits into the element around it, which must have a size of its own. */
export function Lying({
  width,
  height,
  children,
}: {
  width: number;
  height: number;
  children: ComponentChildren;
}) {
  const [cos, sin] = [Math.cos(radians(TURN)), Math.sin(radians(TURN))];
  // How much room it takes on the screen, as parts of its width.
  const across = (width * cos + height * sin) / width;
  const down = ((width * sin + height * cos) * Math.cos(radians(LEAN))) / width;
  return (
    <div class="lying">
      <div class="slab">
        <div
          class="leaning"
          style={{
            aspectRatio: `${width} / ${height}`,
            '--across': across,
            '--down': down,
            '--turn': `${-TURN}deg`,
            '--lean': `${LEAN}deg`,
          }}
        >
          {children}
        </div>
      </div>
    </div>
  );
}
