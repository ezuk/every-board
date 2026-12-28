/**
 * Paints the images of the painting test with the site's own components and styles. Nothing here is
 * in a release.
 */
import { render, type ComponentChildren } from 'preact';

import { dark } from '../app/settings.ts';
import type { Picture, Scene } from '../engine/protocol.ts';
import { PanelArt } from '../paint/Panel.tsx';
import { PictureArt } from '../paint/Picture.tsx';
import '../styles.css';

/** Where the origin of a panel or picture is, in pixels, and how many pixels make one unit. */
export interface Spot {
  x: number;
  y: number;
  scale: number;
}

export type Art = { scene: Scene } | { picture: Picture };

/** What an image needs besides what is on it. */
export interface Frame {
  width: number;
  height: number;
  places: Spot[];
}

/** A box so many pixels from the left and the top, and so wide and high. */
const box = (left: number, top: number, width: number, height: number) => ({
  position: 'absolute',
  left: `${left}px`,
  top: `${top}px`,
  width: `${width}px`,
  height: `${height}px`,
});

function Placed({
  spot,
  size: { width, height },
  children,
}: {
  spot: Spot | undefined;
  size: { width: number; height: number };
  children: ComponentChildren;
}) {
  if (!spot) throw new Error('This panel has no place');
  const { x, y, scale } = spot;
  return <div style={box(x, y, width * scale, height * scale)}>{children}</div>;
}

function Painted({ art, places }: { art: Art; places: Spot[] }) {
  if ('picture' in art) {
    return (
      <Placed spot={places[0]} size={art.picture}>
        <PictureArt of={art.picture} />
      </Placed>
    );
  }
  const { panels, drawings, night } = art.scene;
  return panels.map((panel, at) => (
    <Placed key={at} spot={places[at]} size={panel}>
      <PanelArt
        panel={panel}
        drawings={drawings}
        night={night}
        window={{ x: 0, y: 0, width: panel.width, height: panel.height }}
        hints={true}
        number={at}
        clip={false}
      />
    </Placed>
  ));
}

declare global {
  interface Window {
    paint: (art: Art, frame: Frame) => void;
  }
}

/** Shows one image at the top left of the page, on the ground that boards lie on. */
window.paint = (art, { width, height, places }) => {
  dark.set(matchMedia('(prefers-color-scheme: dark)').matches);
  document.documentElement.dataset.theme = dark.value ? 'dark' : 'light';
  const ground = { background: 'var(--page)', overflow: 'hidden' };
  render(null, document.body);
  render(
    <div style={{ ...ground, ...box(0, 0, width, height) }}>
      <Painted art={art} places={places} />
    </div>,
    document.body,
  );
};
