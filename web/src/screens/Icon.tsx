/** The signs on buttons. Each is drawn on a square of 22 by 22. */
const SIGNS = {
  search: 'M10 3.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 0 0 0-13M15 15l4.5 4.5',
  settings:
    'M3 7h9M17 7h2M3 15h2M10 15h9M15 5a2 2 0 1 0 0 4a2 2 0 0 0 0-4M8 13a2 2 0 1 0 0 4a2 2 0 0 0 0-4',
  back: 'M13.5 4.5L7 11l6.5 6.5',
  close: 'M5 5l12 12M17 5L5 17',
  undo: 'M8 5L4 9l4 4M4 9h9.5a5 5 0 0 1 0 10H10',
  redo: 'M14 5l4 4l-4 4M18 9H8.5a5 5 0 0 0 0 10H12',
  rules: 'M11 6C9 4.4 6.5 4 3 4v14c3.5 0 6 .4 8 2c2-1.6 4.5-2 8-2V4c-3.5 0-6 .4-8 2zM11 6v14',
  more: 'M4.5 11h.01M11 11h.01M17.5 11h.01',
  play: 'M7.5 4.5l10 6.5l-10 6.5z',
  file: 'M6 3h6.5L17 7.5V19H6zM12.5 3v4.5H17',
  done: 'M4.5 11.5l4 4l9-9',
  todo: 'M11 8.5a2.5 2.5 0 1 0 0 5a2.5 2.5 0 0 0 0-5',
  learn: 'M2.5 8L11 4l8.5 4l-8.5 4zM6 10v5c3 2.5 7 2.5 10 0v-5M19.5 8v6',
  paste: 'M7.5 5H5v14h12V5h-2.5M8 3.5h6v3H8zM8 11h6M8 14.5h4',
  other: 'M4 8h9.5c2 0 3 1.5 4 3M14.5 5l3 3l-3 3M18 15H8.5c-2 0-3-1.5-4-3M7.5 18l-3-3l3-3',
} as const;

export type Sign = keyof typeof SIGNS;

export const Icon = ({ of }: { of: Sign }) => (
  <svg class={`icon sign-${of}`} viewBox="0 0 22 22" aria-hidden="true" focusable="false">
    <path d={SIGNS[of]} />
  </svg>
);
