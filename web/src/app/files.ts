/** Reading what a player opens: a game with its definitions, or a saved game. */
import type { Save, TextFile } from '../engine/protocol.ts';
import { isSave } from './storage.ts';

/** The most that the files opened together may hold, in bytes. */
export const LARGEST = 8 * 1024 * 1024;

/** How a report of a problem starts. */
const REPORT = 'Report of a problem\n';

export type Opened =
  | { is: 'game'; file: TextFile; definitions: TextFile[] }
  | { is: 'definitions'; definitions: TextFile[] }
  | { is: 'save'; save: Save }
  | { is: 'problem'; message: string };

const problem = (message: string): Opened => ({ is: 'problem', message });

/** What a set of text files amounts to. */
export function sort(files: TextFile[]): Opened {
  const definitions = files.filter(({ name }) => /\.def$/i.test(name));
  const others = files.filter(({ name }) => !/\.def$/i.test(name));
  const [file, ...more] = others;
  if (!file) {
    return definitions.length ? { is: 'definitions', definitions } : problem('No file was chosen.');
  }
  if (more.length) return problem('Open one game at a time, with its .def files if it needs them.');
  if (file.text.trimStart().startsWith('{')) return saved(file.text);
  // A report of a problem ends with the saved game.
  if (file.text.startsWith(REPORT)) return saved(file.text.trimEnd().split('\n').at(-1) ?? '');
  return { is: 'game', file, definitions };
}

function saved(text: string): Opened {
  try {
    const save: unknown = JSON.parse(text);
    if (isSave(save)) return { is: 'save', save };
  } catch {
    // Said below.
  }
  return problem('This file is not a game and not a saved game.');
}

export async function read(files: Iterable<File>): Promise<Opened> {
  const all = [...files];
  if (all.reduce((sum, file) => sum + file.size, 0) > LARGEST) {
    return problem(
      `${all.length > 1 ? 'These files are' : 'This file is'} too large to be a game.`,
    );
  }
  try {
    return sort(await Promise.all(all.map(async (f) => ({ name: f.name, text: await f.text() }))));
  } catch {
    // A folder, for example.
    return problem('This could not be read as a file.');
  }
}

/** How much of a very long line is shown, in characters. */
const QUOTED = 200;

/** A line of a text, or the part of a long one around a column. Both count from 1. */
export function quote(text: string, line: number, column = 1): string | undefined {
  const whole = text.split('\n')[line - 1]?.trimEnd();
  if (!whole || whole.length <= QUOTED) return whole;
  const start = Math.max(0, Math.min(column - QUOTED / 2, whole.length - QUOTED));
  const end = start + QUOTED;
  return `${start ? '…' : ''}${whole.slice(start, end)}${end < whole.length ? '…' : ''}`;
}

/** Offers a text as a file to keep. */
export function download(name: string, text: string): void {
  const link = document.createElement('a');
  // Not as JSON, which some browsers would add to the name.
  link.href = URL.createObjectURL(new Blob([text], { type: 'application/octet-stream' }));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}

/** The name of a saved game on disk. The iPhone app uses the same ending. */
export const fileName = (name: string) =>
  `${name.replace(/[^\p{Letter}\p{Number}._()'-]+/gu, ' ').trim() || 'game'}.ludsave`;
