/**
 * Sends commands to the engine, one at a time. A command that is stopped, or an engine that fails,
 * ends the Worker and starts a new one. Whoever had a session in the old one restores it. Commands
 * that were waiting and name no session go to the new one.
 */
import type { Argument, Failure, Op, Result } from './protocol.ts';

/** The version of the commands and answers. */
export const PROTOCOL = 1;

export type ToWorker = { is: 'start'; pack: string } | { is: 'command'; text: string };
export type FromWorker =
  { is: 'ready' } | { is: 'answer'; text: string } | { is: 'failed'; message: string };

/** The part of a Worker that the client uses. */
export interface Port {
  postMessage(message: ToWorker): void;
  onmessage: ((event: { data: FromWorker }) => void) | null;
  onerror: ((event: unknown) => void) | null;
  terminate(): void;
}

/** A command that was not carried out. */
export class EngineError extends Error {
  readonly failure: Failure;
  constructor(failure: Failure) {
    super(failure.message);
    this.failure = failure;
  }
}

/** Stopped by the player, broken while it worked, or never loaded. */
type Loss = 'stopped' | 'broken' | 'unloaded';
const LOSS: Record<Loss, string> = {
  stopped: 'The engine was stopped',
  broken: 'The engine broke down',
  unloaded: 'The engine could not be loaded',
};

/** The engine was replaced, so its sessions are gone. */
export class EngineLost extends Error {
  readonly why: Loss;
  constructor(why: Loss) {
    super(LOSS[why]);
    this.why = why;
  }
}

/** The commands that any engine can carry out, because they name no session. */
const ANYWHERE: readonly string[] = ['hello', 'library', 'page', 'open', 'restore'];

interface Waiting {
  op: string;
  text: string;
  resolve: (answer: string) => void;
  reject: (error: Error) => void;
}

export interface Timing {
  /** How long a command may take before the player is offered to stop it. */
  slow: number;
  /** How long before the Worker is ended without being asked. */
  limit: number;
}

export class EngineClient {
  #start: () => Port;
  #pack: string;
  #timing: Timing;
  #port: Port | undefined;
  #ready = false;
  #queue: Waiting[] = [];
  #sent: Waiting | undefined;
  #timers: ReturnType<typeof setTimeout>[] = [];
  #number = 0;
  #failedStarts = 0;
  #generation = 0;
  /** Told when a command has taken long, and when it has ended. */
  onSlow: (slow: boolean) => void = () => {};

  constructor(start: () => Port, pack: string, timing: Timing = { slow: 1500, limit: 120_000 }) {
    this.#start = start;
    this.#pack = pack;
    this.#timing = timing;
  }

  /** Goes up whenever the engine is ended. A session number only counts in the engine that gave it. */
  get generation(): number {
    return this.#generation;
  }

  /** Starts loading the engine, so that it is ready when it is first needed. */
  warm(): void {
    if (this.#port) return;
    const port = this.#start();
    this.#port = port;
    // An engine that was replaced may still have an answer on its way.
    port.onmessage = ({ data }) => this.#port === port && this.#receive(data);
    port.onerror = () => this.#port === port && this.#replace('broken');
    port.postMessage({ is: 'start', pack: this.#pack });
    this.#timers = [setTimeout(() => this.#replace('broken'), this.#timing.limit)];
  }

  async send<O extends Op>(op: O, argument: Argument<O>): Promise<Result<O>> {
    return (await this.request(op, argument)) as Result<O>;
  }

  /** Sends any command and returns its result as it was read. */
  async request(op: string, argument: object): Promise<unknown> {
    const request = ++this.#number;
    const command = JSON.stringify({ v: PROTOCOL, request, op, ...argument });
    const answer = await new Promise<string>((resolve, reject) => {
      this.#queue.push({ op, text: command, resolve, reject });
      this.#next();
    });
    const reply = JSON.parse(answer) as { ok: boolean; result?: unknown; error?: Failure };
    if (reply.ok) return reply.result;
    const failure = reply.error ?? { kind: 'broken', message: 'The engine gave no answer' };
    if (failure.kind === 'broken') {
      this.#replace('broken');
      throw new EngineLost('broken');
    }
    throw new EngineError(failure);
  }

  /** Ends what the engine is doing. It cannot listen while it works, so the Worker is ended. */
  stop(): void {
    this.#replace('stopped');
  }

  close(): void {
    this.#generation++;
    this.#clear();
    this.#port?.terminate();
    this.#port = undefined;
  }

  #next(): void {
    this.warm();
    if (!this.#ready || this.#sent) return;
    this.#sent = this.#queue.shift();
    if (!this.#sent) return;
    this.#clear();
    this.#timers = [
      setTimeout(() => this.onSlow(true), this.#timing.slow),
      setTimeout(() => this.#replace('broken'), this.#timing.limit),
    ];
    this.#port?.postMessage({ is: 'command', text: this.#sent.text });
  }

  #receive(message: FromWorker): void {
    if (message.is === 'failed') {
      this.#replace('broken');
      return;
    }
    this.#clear();
    this.onSlow(false);
    if (message.is === 'ready') {
      this.#ready = true;
      this.#failedStarts = 0;
    } else {
      this.#sent?.resolve(message.text);
      this.#sent = undefined;
    }
    this.#next();
  }

  #clear(): void {
    this.#timers.forEach(clearTimeout);
    this.#timers = [];
  }

  #replace(why: 'stopped' | 'broken'): void {
    // An engine that cannot start at all is not started again and again.
    if (!this.#ready && why === 'broken') this.#failedStarts++;
    const lost = new EngineLost(!this.#ready && why === 'broken' ? 'unloaded' : why);
    const waiting = this.#sent ? [this.#sent, ...this.#queue] : this.#queue;
    // With no command to blame, those that wait would meet the same end.
    const stays = (each: Waiting) =>
      !!this.#sent && each !== this.#sent && ANYWHERE.includes(each.op);
    const kept = waiting.filter(stays);
    const dropped = waiting.filter((each) => !stays(each));
    this.close();
    this.onSlow(false);
    this.#ready = false;
    this.#sent = undefined;
    this.#queue = kept;
    for (const each of dropped) each.reject(lost);
    if (this.#failedStarts < 2) this.warm();
    else this.#failedStarts = 0;
  }
}
