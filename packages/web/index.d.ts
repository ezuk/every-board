import type { Argument, Failure, Op, Result } from './types/protocol.js';
import type { InitInput } from './engine/ludii.js';

export type * from './types/protocol.js';
export { default as init, Engine } from './engine/ludii.js';

export const PROTOCOL: 1;

export class EngineError extends Error {
  failure: Failure;
  constructor(failure: Failure);
}

/** Carries out one command. Throws an `EngineError` if the engine refuses it. */
export type Ask = <O extends Op>(op: O, command: Argument<O>) => Result<O>;

export function start(options?: { wasm?: InitInput; pack?: Uint8Array }): Promise<Ask>;
