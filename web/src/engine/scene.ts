/**
 * The engine sends backdrops and drawings once. This puts each scene back together with what came
 * before.
 */
import type { Drawing, Night, Scene, Shape } from './protocol.ts';

export interface Kept {
  backdrops: Shape[][];
  drawings: Map<string, Drawing>;
  night: Night;
}

export const nothingKept = (): Kept => ({ backdrops: [], drawings: new Map(), night: {} });

/** All colours by night. It stays the same object if nothing is new, so that nothing is painted anew. */
function joined(before: Night, now: Night = {}): Night {
  const isNew = Object.keys(now).some((day) => before[day] !== now[day]);
  return isNew ? { ...before, ...now } : before;
}

/** The scene with all its parts, and what to keep for the next one. */
export function complete(scene: Scene, kept: Kept): { scene: Scene; kept: Kept } {
  const before = scene.complete ? nothingKept() : kept;
  const drawings = new Map(before.drawings);
  for (const drawing of scene.drawings) drawings.set(drawing.name, drawing);
  const night = joined(before.night, scene.night);
  const panels = scene.panels.map((panel, at) => ({
    ...panel,
    backdrop: panel.backdrop ?? before.backdrops[at] ?? [],
  }));
  return {
    scene: { ...scene, complete: true, night, panels, drawings: [...drawings.values()] },
    kept: { backdrops: panels.map((panel) => panel.backdrop), drawings, night },
  };
}
