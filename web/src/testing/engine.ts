/** The app's own engine client, watched by the test. */
import { EngineClient } from '../engine/client.ts';

export class WatchedEngine extends EngineClient {
  /** The first command that was not carried out since `watch` was called. */
  failure: Error | undefined;
  #sent: (op: string, argument: object) => void = () => {};
  #answered: (result: unknown) => void = () => {};

  /** Tells `sent` about every command and `answered` about every result from now on. */
  watch(sent: (op: string, argument: object) => void, answered: (result: unknown) => void): void {
    this.failure = undefined;
    this.#sent = sent;
    this.#answered = answered;
  }

  override async request(op: string, argument: object): Promise<unknown> {
    this.#sent(op, argument);
    try {
      const result = await super.request(op, argument);
      this.#answered(result);
      return result;
    } catch (error) {
      this.failure ??= error instanceof Error ? error : new Error(String(error));
      throw error;
    }
  }
}
