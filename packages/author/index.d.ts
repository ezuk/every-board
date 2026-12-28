/** What a command has to say. */
export interface Answer {
  /** 0: all is well. 1: something is wrong with the file. 2: the command was not understood. 3: the checker failed. */
  code: 0 | 1 | 2 | 3;
  /** What to print. */
  text: string;
  /** A picture to write, if one was asked for. */
  file?: { name: string; content: Uint8Array };
}

/** The names of the files that a command needs. */
export function needs(args: string[]): string[];

/** Runs a command, such as `['try', 'game.lud']`, with the texts of the files that it needs. */
export function run(args: string[], files?: Record<string, string>): Answer;

/** Does the same, and gives the answer as an object. */
export function ask(args: string[], files?: Record<string, string>): Record<string, unknown>;
