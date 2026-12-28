/**
 * The report of a run: a file of lines that is only added to, so that a run can be interrupted at
 * any moment and go on later. Also the counting of what passed.
 */
import { FORMAT, type Named } from './pack.ts';

export const TESTS = ['match', 'display', 'touch'] as const;
export type Test = (typeof TESTS)[number];

/** How one recording went. */
export type Outcome = Named & Record<Test, boolean> & { problem: string };

export const FAULTS = ['digest', 'touch', 'drawing'] as const;
export type Fault = (typeof FAULTS)[number];

/** How often a recording may be started without an outcome before it counts as failed. */
export const TRIES = 2;

export const keyOf = ({ game, recording }: Named) => `${game}\n${recording}`;

/** The first line of a report. A report that begins differently is started again. */
export const header = (of: {
  tests: string;
  build: string;
  browser: string;
  fault: Fault | null;
}) =>
  JSON.stringify({
    format: FORMAT,
    tests: of.tests,
    build: of.build,
    browser: of.browser,
    ...(of.fault && { fault: of.fault }),
  });

/** Says that a recording is about to run, or with `false` that the app itself ended it early. */
export const started = ({ game, recording }: Named, is: boolean) =>
  JSON.stringify({ game, recording, started: is });

export const failed = ({ game, recording }: Named, problem: string): Outcome => ({
  game,
  recording,
  match: false,
  display: false,
  touch: false,
  problem,
});

/** What the lines of a report say. */
export class Report {
  /** The outcomes of the recordings that have one. Of two for the same recording the first counts. */
  readonly done = new Map<string, Outcome>();
  /** How often each recording was started and neither finished nor ended by the app. */
  readonly starts = new Map<string, number>();

  constructor(lines: Iterable<string> = []) {
    for (const line of lines) this.add(line);
  }

  /** Takes in one line. A line that was cut off by an interruption does not parse. */
  add(line: string): void {
    let found: Partial<Outcome & { started: boolean }>;
    try {
      found = (JSON.parse(line) ?? {}) as typeof found;
    } catch {
      return;
    }
    const { game, recording } = found;
    if (typeof game !== 'string' || typeof recording !== 'string') return;
    const key = keyOf({ game, recording });
    if (TESTS.every((test) => typeof found[test] === 'boolean')) {
      if (!this.done.has(key)) this.done.set(key, found as Outcome);
    } else if (typeof found.started === 'boolean') {
      const before = this.starts.get(key) ?? 0;
      this.starts.set(key, found.started ? before + 1 : Math.max(before - 1, 0));
    }
  }
}

export interface Count {
  test: Test;
  games: number;
  recordings: number;
}

/** How many games and recordings pass. A game passes when all of its recordings have. */
export function count(done: ReadonlyMap<string, Outcome>, cases: Named[]): Count[] {
  return TESTS.map((test) => {
    const games = new Map<string, boolean>();
    let recordings = 0;
    for (const each of cases) {
      const good = done.get(keyOf(each))?.[test] === true;
      if (good) recordings++;
      games.set(each.game, good && (games.get(each.game) ?? true));
    }
    return { test, games: [...games.values()].filter(Boolean).length, recordings };
  });
}

/** Whether every recording of the test pack has passed all three tests. */
export const hasPassed = (counts: Count[], cases: Named[]) =>
  cases.length > 0 && counts.every(({ recordings }) => recordings === cases.length);

export const failures = (done: ReadonlyMap<string, Outcome>) =>
  [...done.values()].filter((outcome) => TESTS.some((test) => !outcome[test]));

export const countLine = ({ test, games, recordings }: Count, all: number, cases: number) =>
  `${test.padEnd(8)}${String(games).padStart(5)} of ${all} games, ${recordings} of ${cases} recordings`;
