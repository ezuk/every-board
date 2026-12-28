/**
 * Reads a test pack, and refuses one that is not whole: a test that was cut short would pass.
 * The format is described in `docs/TESTING.md`.
 */
import { PROTOCOL } from '../engine/client.ts';
import {
  flag,
  list,
  number,
  object,
  optional,
  text,
  type Infer,
  type Schema,
} from '../engine/schema.ts';

/** The number of the test pack format that this app reads. */
export const FORMAT = 2;

/** A touch `[panel, x, y]`, or the number of a choice. */
export type Step = [number, number, number] | number;

const step: Schema<Step> = {
  read(value, path) {
    const isStep =
      typeof value === 'number' ||
      (Array.isArray(value) && value.length === 3 && value.every((each) => Number.isFinite(each)));
    if (!isStep) throw new Error(`${path}: neither a touch nor a choice`);
    return value as Step;
  },
};

const index = object({
  format: number,
  protocol: number,
  pack: text,
  games: number,
  recordings: number,
  files: list(object({ name: text, digest: text, recordings: number })),
});

const recording = object({
  game: text,
  recording: text,
  options: list(text),
  chance: text,
  start: text,
  turns: list(object({ do: list(step), digest: text })),
  end: object({ over: flag, status: text }),
  problem: optional(text),
});

export type Index = Infer<typeof index>;
export type Case = Infer<typeof recording>;

/** What the counting needs to know about a recording. */
export interface Named {
  game: string;
  recording: string;
}

export interface TestPack {
  index: Index;
  /** The digest of `index.json`. */
  digest: string;
  /** Every recording, in the order of the files. */
  cases: Named[];
  /** The first recording with a turn, and the first with a touch, for a fault to be put into. */
  first: { turn: Named | undefined; touch: Named | undefined };
  /** The recordings of one file, read one line at a time. */
  read(file: number): Promise<Iterable<Case>>;
}

/** The bytes of a file of the test pack. */
export type Source = (name: string) => Promise<Uint8Array>;

/** The 64-bit FNV-1a hash of some bytes as 16 hexadecimal digits. */
export function digest(bytes: Uint8Array): string {
  // Four parts of 16 bits each, the lowest first. The prime is 0x100000001b3.
  let [a, b, c, d] = [0x2325, 0x8422, 0x9ce4, 0xcbf2];
  for (const byte of bytes) {
    a ^= byte;
    const low = a * 0x1b3;
    const second = b * 0x1b3 + (low >>> 16);
    const third = c * 0x1b3 + a * 0x100 + (second >>> 16);
    const high = d * 0x1b3 + b * 0x100 + (third >>> 16);
    [a, b, c, d] = [low & 0xffff, second & 0xffff, third & 0xffff, high & 0xffff];
  }
  return [d, c, b, a].map((part) => part.toString(16).padStart(4, '0')).join('');
}

const decoder = new TextDecoder('utf-8', { fatal: true });

function json(line: string, name: string): unknown {
  try {
    return JSON.parse(line);
  } catch {
    throw new Error(`${name} holds a line that cannot be read`);
  }
}

function* parsed(text: string, name: string): Generator<Case> {
  let start = 0;
  while (start < text.length) {
    let end = text.indexOf('\n', start);
    if (end < 0) end = text.length;
    yield recording.read(json(text.slice(start, end), name), name);
    start = end + 1;
  }
}

/**
 * Reads the whole test pack once to check it. `pack` is what the engine of this app holds: the
 * digest of its `pack.json`, and how many games it has.
 */
export async function openTests(
  source: Source,
  pack: { digest: string; games: number },
): Promise<TestPack> {
  const bytes = await source('index.json');
  const found = index.read(json(decoder.decode(bytes), 'index.json'), 'index.json');
  if (found.format !== FORMAT || found.protocol !== PROTOCOL) {
    throw new Error('The test pack has another format. Write it again.');
  }
  if (found.pack !== pack.digest) {
    throw new Error('The test pack was written for another game pack. Write it again.');
  }
  if (found.games !== pack.games) {
    throw new Error(`The test pack is of ${found.games} games, and the app has ${pack.games}.`);
  }
  const read = async (number: number) => {
    const file = found.files[number];
    if (!file) throw new Error(`The test pack has no file ${number}`);
    const content = await source(file.name);
    if (digest(content) !== file.digest) throw new Error(`${file.name} has been changed.`);
    return parsed(decoder.decode(content), file.name);
  };
  const cases: Named[] = [];
  const known = new Set<string>();
  const first: TestPack['first'] = { turn: undefined, touch: undefined };
  for (const [at, file] of found.files.entries()) {
    const before = cases.length;
    for (const each of await read(at)) {
      const named = { game: each.game, recording: each.recording };
      const key = JSON.stringify(named);
      if (known.has(key)) throw new Error(`${each.game} ${each.recording} is there twice.`);
      known.add(key);
      cases.push(named);
      if (each.turns.length) first.turn ??= named;
      if (each.turns.some((turn) => turn.do.some(Array.isArray))) first.touch ??= named;
    }
    if (cases.length - before !== file.recordings) {
      throw new Error(`${file.name} does not hold ${file.recordings} recordings.`);
    }
  }
  if (!cases.length || cases.length !== found.recordings) {
    throw new Error(`The test pack holds ${cases.length} recordings, not ${found.recordings}.`);
  }
  return { index: found, digest: digest(bytes), cases, first, read };
}
