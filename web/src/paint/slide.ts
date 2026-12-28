/** Lets the pieces that have just moved slide from where they were. */
import type { Scene } from '../engine/protocol.ts';
import { screenOf, within, type Placed } from './coords.ts';

const DURATION = 200;

export function slide(area: Element, scene: Scene, placed: Placed[]): void {
  scene.panels.forEach((panel, number) => {
    const here = placed.find((each) => each.panel === number);
    const svg = area.querySelector(`svg[data-panel="${number}"]`);
    if (!here || !svg) return;
    panel.pieces.forEach((piece, at) => {
      if (!piece.from) return;
      const start = screenOf(placed, piece.from.panel, piece.from.at);
      const element = svg.querySelector(`[data-piece="${at}"]`);
      if (!start || !(element instanceof SVGElement)) return;
      const from = within(here, start);
      const offset = `translate(${from.x - piece.at.x}px, ${from.y - piece.at.y}px)`;
      element.animate([{ transform: offset }, { transform: 'translate(0, 0)' }], {
        duration: DURATION,
        easing: 'ease-in-out',
      });
    });
  });
}
