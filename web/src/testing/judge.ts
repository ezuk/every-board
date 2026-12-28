/** What a recording has shown so far about the three tests. */
import type { Named } from './pack.ts';
import type { Outcome, Test } from './report.ts';

/** The most characters of a problem that are kept. */
const LONGEST = 300;

export class Judge {
  #outcome: Outcome;
  /** Whether a view was ever shown. */
  shown = false;
  /** Which part of the recording is being played, to be written before a problem. */
  part = 'the opening';

  constructor({ game, recording }: Named) {
    this.#outcome = { game, recording, match: true, display: true, touch: true, problem: '' };
  }

  /** Notes a failure of some tests. The first problem is kept. */
  fail(tests: Test[], problem: string): void {
    for (const test of tests) this.#outcome[test] = false;
    const where = this.part && `${this.part}: `;
    this.#outcome.problem ||= `${where}${problem}`.slice(0, LONGEST);
  }

  /** Compares a digest. The first half stands for the move that was made. */
  digest(found: string, wanted: string): void {
    if (found.slice(0, 8) !== wanted.slice(0, 8)) {
      this.fail(['touch', 'match'], 'another move was made');
    } else if (found !== wanted) {
      this.fail(['match'], 'the position has another digest');
    }
  }

  /** The recording cannot go on: a move cannot be made. */
  stuck(problem: string): void {
    this.fail(this.shown ? ['match', 'touch'] : ['match', 'touch', 'display'], problem);
  }

  /** The engine or the app broke. */
  crashed(problem: string): void {
    this.fail(['match', 'display', 'touch'], problem);
  }

  get outcome(): Outcome {
    return this.#outcome;
  }
}
