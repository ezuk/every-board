/** The engine in WASM, and a way to send it commands. */
import init, { Engine } from './engine/ludii.js';

export { Engine, init };

/** The version of the commands and answers. */
export const PROTOCOL = 1;

/** A command that was not carried out. */
export class EngineError extends Error {
  constructor(failure) {
    super(failure.message);
    this.name = 'EngineError';
    this.failure = failure;
  }
}

/** A pack without games, for files of your own. */
const EMPTY = '{"version":1,"origin":"none","definitions":[],"games":[]}';

/**
 * Starts an engine and gives back the function that asks it. `wasm` is what to load the engine
 * from, if not the file beside this one. `pack` is the file with all games.
 */
export async function start({ wasm, pack = new TextEncoder().encode(EMPTY) } = {}) {
  await init(wasm === undefined ? undefined : { module_or_path: wasm });
  const engine = new Engine(pack);
  let request = 0;
  return (op, command = {}) => {
    const text = JSON.stringify({ ...command, v: PROTOCOL, request: ++request, op });
    const reply = JSON.parse(engine.answer(text));
    if (!reply.ok) throw new EngineError(reply.error);
    return reply.result;
  };
}
