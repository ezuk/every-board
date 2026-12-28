/** The player's choices about the look and feel of the app. */
import { Store } from './store.ts';

export interface Settings {
  appearance: 'system' | 'light' | 'dark';
  /** Whether to show where pieces can go. */
  hints: boolean;
  /** Whether to write coordinates around boards. */
  coordinates: boolean;
  animation: boolean;
}

const KEY = 'every-board.settings';
const DEFAULTS: Settings = {
  appearance: 'system',
  hints: true,
  coordinates: false,
  animation: true,
};

function read(): Settings {
  try {
    const kept = JSON.parse(localStorage.getItem(KEY) ?? '{}') as Partial<Settings>;
    return { ...DEFAULTS, ...kept };
  } catch {
    return DEFAULTS;
  }
}

const system = matchMedia('(prefers-color-scheme: dark)');

/** Whether the app is dark, by the player's choice or that of the system. */
export const dark = new Store(false);

function show() {
  const { appearance } = settings.value;
  const isDark = appearance === 'system' ? system.matches : appearance === 'dark';
  document.documentElement.dataset.theme = isDark ? 'dark' : 'light';
  // The colour that some browsers give their own bars.
  for (const bar of document.querySelectorAll('meta[name=theme-color]'))
    bar.setAttribute('content', isDark ? '#260f20' : '#ffffff');
  if (isDark !== dark.value) dark.set(isDark);
}

export const settings = new Store(DEFAULTS);

export function loadSettings(): void {
  settings.set(read());
  show();
  system.addEventListener('change', show);
  settings.follow((value) => {
    show();
    try {
      localStorage.setItem(KEY, JSON.stringify(value));
    } catch {
      // The choice then only lasts until the page is closed.
    }
  });
}

/** Whether pieces should slide to their places. */
export const slides = () =>
  settings.value.animation && !matchMedia('(prefers-reduced-motion: reduce)').matches;
