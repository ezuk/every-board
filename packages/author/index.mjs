// The checker for authors of games, as functions. It needs nothing but the files beside it.

import { readFileSync } from 'node:fs';

import { Checker, initSync } from './engine/author.mjs';

const beside = (name) => new URL(`./engine/${name}`, import.meta.url);

let checker;

/** Loads the engine at its first use, and again after a crash. */
function ready() {
  if (!checker) {
    initSync({ module: readFileSync(beside('author_bg.wasm')) });
    checker = new Checker(readFileSync(beside('definitions.json'), 'utf8'));
  }
  return checker;
}

/** The names of the files that a command needs. */
export function needs(args) {
  ready();
  return Checker.needs(args);
}

/**
 * Runs a command, such as ['try', 'game.lud'], with the texts of the files that it needs. Gives
 * the exit code, the text to print and, for pictures, the file to write.
 */
export function run(args, files = {}) {
  const names = Object.keys(files);
  try {
    const answer = ready().run(args, names, names.map((name) => String(files[name])));
    const { code, text, fileName, file } = answer;
    answer.free();
    return fileName === undefined ? { code, text } : { code, text, file: { name: fileName, content: file } };
  } catch (error) {
    // Whatever the engine was doing is lost, so the next command starts a new one.
    checker = undefined;
    return { code: 3, text: `The checker stopped unexpectedly: ${error.message}\n` };
  }
}

/** Does the same, and gives the answer as an object. docs/AUTHOR-TOOL.md describes each of them. */
export function ask(args, files = {}) {
  const { code, text, file } = run([...args, '--json'], files);
  const answer = code === 3 ? { problem: text.trim() } : JSON.parse(text);
  return file ? { ...answer, content: file.content } : answer;
}
