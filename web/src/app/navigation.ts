/** Moving between screens, so that the back button leads where the player came from. */
import { address, parse, type Route } from './route.ts';
import { Store } from './store.ts';

export const route = new Store<Route>({ screen: 'library' });

interface State {
  depth: number;
}

const depth = () => (history.state as State | null)?.depth ?? 0;

export function follow(): void {
  const show = () => route.set(parse(location.hash));
  addEventListener('popstate', show);
  addEventListener('hashchange', show);
  show();
}

export function navigate(to: Route, replace = false): void {
  // Opening one file after another takes one step back, not several.
  const same = address(to) === location.hash;
  if (replace || same) history.replaceState({ depth: depth() }, '', address(to));
  else history.pushState({ depth: depth() + 1 }, '', address(to));
  route.set(to);
}

/** Leaves a screen for the one below it, or for `to` if it was opened from outside. */
export function back(to: Route = { screen: 'library' }): void {
  if (depth() > 0) history.back();
  else navigate(to, true);
}
