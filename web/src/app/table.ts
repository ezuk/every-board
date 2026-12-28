/**
 * One game being played: sends what the player does, keeps every change, lets the computer think,
 * and goes on from the last save if the engine is lost.
 */
import { EngineClient, EngineError, EngineLost } from '../engine/client.ts';
import type {
  Argument,
  Failure,
  Op,
  Pos,
  Results,
  Scene,
  Seat,
  Subject,
  Turn,
  View,
} from '../engine/protocol.ts';
import { complete, nothingKept } from '../engine/scene.ts';
import { isSave, type Stored } from './storage.ts';
import { Store } from './store.ts';

export interface TableState {
  view: View | null;
  /** Whether something the player did is still being carried out. */
  busy: boolean;
  thinking: boolean;
  /** Set when the computer was stopped and waits to be told to go on. */
  paused: boolean;
  /** One line about something that happened to the game. */
  notice: string;
  /** Whether the last change could not be stored. */
  unsaved: boolean;
  /** Why the game cannot be shown at all. */
  problem: Failure | null;
}

export interface Keep {
  put(game: Stored): Promise<unknown>;
}

/** What a table can be given besides its engine, storage and game. */
export interface Setting {
  /** Whether to write coordinates around the board. */
  coordinates?: boolean;
  now?: () => number;
  /** Waits for some milliseconds. */
  pause?: (time: number) => Promise<void>;
  /** Opens a tutorial afresh. A tutorial cannot be restored from a save. */
  again?: (() => Promise<Results['view']>) | undefined;
}

/** How long the computer thinks about a move, and each step of it, in milliseconds. */
const THINKING = 1000;
/** How long it thinks about each further move that a person has to wait for. */
const FURTHER = 500;
const STEP = 60;
/** The work of the first step of each move, and how much more the next step may do. */
const FIRST = 20_000;
const GROWTH = 4;

const wait = (time: number) => new Promise<void>((resolve) => setTimeout(resolve, time));

/** 32 random bytes from the secure source of the device, in hexadecimal. */
export const seed = () =>
  Array.from(crypto.getRandomValues(new Uint8Array(32)), (byte) =>
    byte.toString(16).padStart(2, '0'),
  ).join('');

type Act = 'touch' | 'pick' | 'play' | 'look' | 'undo' | 'redo' | 'restart' | 'seats' | 'coach';
/** The commands that change what a save holds even if the number of decisions stays. */
const REWRITES: Op[] = ['undo', 'redo', 'restart', 'seats'];

/** What came of a step of thinking: the move, nothing more to find out, or neither yet. */
type Step = 'moved' | 'done' | 'more';

const DAMAGED: Failure = { kind: 'refused', message: 'This saved game is damaged.' };

const LOST: Record<EngineLost['why'], Failure> = {
  stopped: { kind: 'cancelled', message: 'Setting up this game was stopped.' },
  broken: { kind: 'broken', message: 'The engine could not set up this game.' },
  unloaded: { kind: 'broken', message: 'The engine could not be loaded. Check the connection.' },
};

/** Why something could not be done, in words for the player. */
export const failureOf = (error: unknown): Failure =>
  error instanceof EngineError
    ? error.failure
    : LOST[error instanceof EngineLost ? error.why : 'broken'];

export class Table {
  readonly state = new Store<TableState>({
    view: null,
    busy: false,
    thinking: false,
    paused: false,
    notice: '',
    unsaved: false,
    problem: null,
  });
  #engine: EngineClient;
  #keep: Keep | null;
  #stored: Stored;
  #session: number | undefined;
  /** The engine that the session is in. */
  #generation = 0;
  #kept = nothingKept();
  /** Goes up whenever the player interrupts the computer. */
  #interruptions = 0;
  /** The changes being carried out and stored. */
  #change: Promise<void> = Promise.resolve();
  #left = false;
  #deleted = false;
  #coordinates: boolean;
  #now: () => number;
  #pause: (time: number) => Promise<void>;
  #again: (() => Promise<Results['view']>) | undefined;

  constructor(
    engine: EngineClient,
    /** Where changes are stored, or null to store nothing. */
    keep: Keep | null,
    stored: Stored,
    { coordinates = false, now = () => performance.now(), pause = wait, again }: Setting = {},
  ) {
    this.#engine = engine;
    this.#keep = keep;
    this.#stored = stored;
    this.#coordinates = coordinates;
    this.#now = now;
    this.#pause = pause;
    this.#again = again;
  }

  get stored(): Stored {
    return this.#stored;
  }

  /** Shows a session that has just been opened, or else restores the save. */
  async start(opened?: Results['view']): Promise<void> {
    await this.#finish(this.#begin(opened));
    await this.#computer();
  }

  async #begin(opened?: Results['view']): Promise<void> {
    if (opened) await this.#adopt(opened);
    else if (!(await this.#restore())) return;
    // Neither a new game nor an imported save is stored yet.
    await this.#write();
  }

  touch = (panel: number, { x, y }: Pos, reach: number) =>
    this.#act('touch', { panel, x, y, reach });
  pick = (panel: number, spot: number) => this.#act('pick', { panel, spot });
  play = (choice: number) => this.#act('play', { choice });
  look = () => this.#act('look', {});
  undo = () => this.#act('undo', {});
  redo = () => this.#act('redo', {});
  restart = () => this.#act('restart', { seed: seed() });
  seats = (seats: Seat[]) => this.#act('seats', { seats });
  coach = (act: 'next' | 'ending' | 'again' | 'reveal') => this.#act('coach', { act });

  /** Lets the computer go on. */
  resume(): Promise<void> {
    this.state.change({ paused: false, notice: '' });
    return this.#computer();
  }

  /** Stops the computer until it is told to go on. */
  pause(): void {
    this.#interruptions++;
    this.state.change({ paused: true, thinking: false });
  }

  /** Tries again after the game could not be shown. */
  async retry(): Promise<void> {
    this.state.change({ problem: null });
    await this.start();
  }

  async history(): Promise<Turn[]> {
    if (!(await this.#here()) || this.#session === undefined) return [];
    const result = await this.#engine.send('history', { session: this.#session });
    return result.turns;
  }

  /** What a report of a problem with this game is about. */
  async subject(): Promise<Subject> {
    const { problem } = this.state.value;
    if (problem) return { save: this.#stored.save, trouble: problem.message };
    if (!(await this.#here()) || this.#session === undefined) return { save: this.#stored.save };
    return { session: this.#session };
  }

  async recall(decisions: number): Promise<Scene | null> {
    if (!(await this.#here()) || this.#session === undefined) return null;
    const result = await this.#engine.send('recall', { session: this.#session, decisions });
    return complete(result.scene, nothingKept()).scene;
  }

  /** Gives the session back, after storing a change that is still being made. */
  async leave(): Promise<void> {
    this.#left = true;
    this.#interruptions++;
    await this.#change;
    const session = this.#session;
    if (session === undefined || this.#generation !== this.#engine.generation) return;
    await this.#engine.send('close', { session }).catch(() => {});
  }

  /** Makes sure that nothing is stored any more. */
  delete(): void {
    this.#deleted = true;
  }

  /** Restores the game if the engine that held it has been replaced by someone else's trouble. */
  async #here(): Promise<boolean> {
    if (this.#generation === this.#engine.generation) return true;
    return this.#restore();
  }

  async #act<O extends Act>(op: O, rest: Omit<Argument<O>, 'session' | 'revision'>): Promise<void> {
    if (this.state.value.busy || this.#left) return;
    this.#interruptions++;
    this.state.change({ busy: true, thinking: false, paused: false, notice: '' });
    await this.#finish(this.#carryOut(op, rest));
    this.state.change({ busy: false });
    await this.#computer();
  }

  async #carryOut<O extends Act>(op: O, rest: Omit<Argument<O>, 'session' | 'revision'>) {
    if (!(await this.#here())) return;
    const { view } = this.state.value;
    const session = this.#session;
    if (session === undefined || !view) return;
    const rewrites = REWRITES.includes(op);
    // Taking back and starting again count whatever the computer has done since.
    const which = rewrites ? { session } : { session, revision: view.revision };
    const result = await this.#engine.send(op, { ...which, ...rest });
    this.#show(result);
    // The computer would answer at once and make taking back pointless.
    if (op === 'undo') this.state.change({ paused: result.view.computer });
    if (rewrites || result.view.decisions !== view.decisions) await this.#write();
  }

  /** Waits for a change, and brings the game back if it goes wrong. */
  async #finish(change: Promise<void>): Promise<void> {
    const finished = change.catch((error: unknown) => this.#recover(error));
    this.#change = Promise.all([this.#change, finished]).then(() => {});
    await finished;
  }

  /** Shows a session that the engine has just set up, the way the player likes boards. */
  async #adopt(opened: Results['view']): Promise<void> {
    if (!this.#coordinates) return this.#show(opened);
    const { session } = opened;
    this.#show(await this.#engine.send('view', { session, coordinates: true }));
  }

  #show(result: Results['view']): void {
    this.#session = result.session;
    this.#generation = this.#engine.generation;
    const { scene, kept } = complete(result.view.scene, this.#kept);
    this.#kept = kept;
    this.state.change({ view: { ...result.view, scene }, problem: null });
  }

  async #write(): Promise<void> {
    const view = this.state.value.view;
    if (!this.#keep || this.#session === undefined || !view) return;
    const { save, picture } = await this.#engine.send('save', { session: this.#session });
    this.#stored = { ...this.#stored, save, picture, over: view.over, updated: Date.now() };
    if (this.#deleted) return;
    const stored = await this.#keep.put(this.#stored).then(
      () => true,
      () => false,
    );
    if (this.state.value.unsaved === stored) this.state.change({ unsaved: !stored });
  }

  async #restore(): Promise<boolean> {
    try {
      const { save } = this.#stored;
      if (!isSave(save)) throw new EngineError(DAMAGED);
      this.#kept = nothingKept();
      await this.#adopt(
        this.#again ? await this.#again() : await this.#engine.send('restore', { save }),
      );
      return true;
    } catch (error) {
      this.#session = undefined;
      this.state.change({ problem: failureOf(error), view: null });
      return false;
    }
  }

  async #recover(error: unknown): Promise<void> {
    if (this.#left) return;
    if (error instanceof EngineError) {
      const { kind, message } = error.failure;
      if (kind === 'stale') {
        await this.#showAgain();
        return;
      }
      if (kind !== 'missing') {
        this.state.change({ notice: message });
        return;
      }
    }
    const stopped = error instanceof EngineLost && error.why === 'stopped';
    if (await this.#restore()) {
      const lesson = 'Something went wrong inside the engine. The tutorial has started again.';
      this.state.change({
        // Whatever stopped the computer would stop it again, so the player says when to go on.
        paused: true,
        notice: this.#again
          ? lesson
          : stopped
            ? 'Stopped. The game is as it was last saved.'
            : 'Something went wrong inside the engine. The game was restored from the last save.',
      });
    }
  }

  /** Shows what the engine has, after an answer that came too late. */
  async #showAgain(): Promise<void> {
    if (this.#session === undefined) return;
    this.#kept = nothingKept();
    try {
      this.#show(await this.#engine.send('view', { session: this.#session }));
    } catch {
      await this.#restore();
    }
  }

  /** Makes the computer's moves for as long as it is its turn. */
  async #computer(): Promise<void> {
    const turn = ++this.#interruptions;
    const interrupted = () => turn !== this.#interruptions || this.#left;
    let began = this.#now();
    let work = FIRST;
    let time = THINKING;
    while (!interrupted() && this.#isComputersTurn()) {
      this.state.change({ thinking: true });
      const at = this.#now();
      let step: Step;
      try {
        step = await this.#think(work, at - began >= time);
      } catch (error) {
        if (interrupted()) return;
        await this.#recover(error);
        if (!interrupted()) this.state.change({ paused: true });
        break;
      }
      const now = this.#now();
      const moved = step === 'moved';
      // The rest of the second passes without work, so that the move still does not come at once.
      if (step === 'done') await this.#pause(Math.max(began + time - now, 0));
      const growth = Math.min(STEP / Math.max(now - at, 1), GROWTH);
      work = moved ? FIRST : Math.round(Math.min(Math.max(work * growth, 1000), 1e9));
      if (!moved) continue;
      began = now;
      const { players = [] } = this.state.value.view ?? {};
      if (players.some(({ seat }) => seat === 'human')) time = FURTHER;
    }
    if (!interrupted()) this.state.change({ thinking: false });
  }

  #isComputersTurn(): boolean {
    const { view, paused } = this.state.value;
    return !paused && !!view?.computer && !view.over && view.passTo === null;
  }

  /** One step of thinking. */
  async #think(work: number, finish: boolean): Promise<Step> {
    const { view } = this.state.value;
    if (this.#session === undefined || !view) return 'more';
    const which = { session: this.#session, revision: view.revision };
    const result = await this.#engine.send('think', { ...which, seed: seed(), work, finish });
    if (result.is !== 'view') return result.done ? 'done' : 'more';
    this.#show(result);
    await this.#finish(this.#write());
    return 'moved';
  }
}
