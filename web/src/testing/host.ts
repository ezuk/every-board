/**
 * Who keeps the report: the browser itself, or the command line that drives it, which then shares
 * the recordings among its pages.
 */
import type { Named } from './pack.ts';
import { keyOf, Report } from './report.ts';

export interface Host {
  /** The lines of the report under this first line. A report of something else is started again. */
  open(header: string): Promise<string[]>;
  /**
   * Takes a recording for this page, and says how often it has been started without an outcome.
   * Null if it has one or another page has it.
   */
  claim(recording: Named): Promise<number | null>;
  append(line: string): Promise<void>;
  /** Says that the page is still working. */
  beat(): void;
}

/** What `tools/games.ts` puts on the page. */
export type Driven = Omit<Host, 'beat'> & {
  beat(): Promise<void>;
  end(refusal: string): Promise<void>;
  fault: string | null;
};

const PREFIX = 'every-board-test:';

/** The report in the browser, a line under each key. Writing is done when the call returns. */
export class Kept implements Host {
  #lines: string[] = [];
  #report = new Report();
  #storage: Storage;
  #prefix: string;

  /** Each `name` has a report of its own, so that a run with a fault leaves the other alone. */
  constructor(storage: Storage, name = 'all') {
    this.#storage = storage;
    this.#prefix = `${PREFIX}${name}:`;
  }

  /** Whether a run is to go on, also after the page has been loaded again. */
  get running(): boolean {
    return this.#storage.getItem(`${this.#prefix}running`) !== null;
  }

  set running(is: boolean) {
    if (is) this.#storage.setItem(`${this.#prefix}running`, 'yes');
    else this.#storage.removeItem(`${this.#prefix}running`);
  }

  #header(): string | null {
    return this.#storage.getItem(`${this.#prefix}header`);
  }

  #line(at: number): string | null {
    return this.#storage.getItem(`${this.#prefix}${at}`);
  }

  open(header: string): Promise<string[]> {
    if (this.#header() !== header) {
      this.clear();
      this.#storage.setItem(`${this.#prefix}header`, header);
    }
    this.#lines = [];
    for (let at = 0; ; at++) {
      const line = this.#line(at);
      if (line === null) break;
      this.#lines.push(line);
    }
    this.#report = new Report(this.#lines);
    return Promise.resolve([...this.#lines]);
  }

  claim(recording: Named): Promise<number | null> {
    const key = keyOf(recording);
    const done = this.#report.done.has(key);
    return Promise.resolve(done ? null : (this.#report.starts.get(key) ?? 0));
  }

  append(line: string): Promise<void> {
    try {
      this.#storage.setItem(`${this.#prefix}${this.#lines.length}`, line);
    } catch {
      return Promise.reject(new Error('This browser cannot store any more of the report.'));
    }
    this.#lines.push(line);
    this.#report.add(line);
    return Promise.resolve();
  }

  beat(): void {}

  /** The whole report as a file. */
  text(): string {
    return [this.#header(), ...this.#lines, ''].join('\n');
  }

  /** Deletes the report, so that everything is tried again. */
  clear(): void {
    for (let at = 0; this.#line(at) !== null; at++) {
      this.#storage.removeItem(`${this.#prefix}${at}`);
    }
    this.#storage.removeItem(`${this.#prefix}header`);
    this.#lines = [];
    this.#report = new Report();
  }
}
