/**
 * Plays one recording at the app's own table: its engine client and Worker, its components, and
 * its handling of fingers.
 */
import { render } from 'preact';

import { Table } from '../app/table.ts';
import { EngineError, EngineLost } from '../engine/client.ts';
import { results, type Pos, type Results, type Save, type View } from '../engine/protocol.ts';
import { measure } from '../screens/Boards.tsx';
import { TableView } from '../screens/Table.tsx';
import type { WatchedEngine } from './engine.ts';
import { isClose, isInSight, press, reach, shownAt, tap, turnsBack } from './finger.ts';
import { Judge } from './judge.ts';
import { Painter } from './paintable.ts';
import type { Case, Step } from './pack.ts';
import type { Fault, Outcome } from './report.ts';

export interface Stage {
  engine: WatchedEngine;
  /** Where the table is painted. */
  holder: HTMLElement;
  stop: AbortSignal;
  /** Told before every turn. */
  turn: (number: number, of: number) => void;
}

/** A move that cannot be made. */
class Stuck extends Error {}

const channel = new MessageChannel();

/** After what is waiting to be done, which includes rendering what has changed. */
const turnOver = () =>
  new Promise<void>((done) => {
    channel.port1.onmessage = () => done();
    channel.port2.postMessage(0);
  });

/** After the next frame has been painted. */
const frame = () =>
  new Promise<void>((done) => requestAnimationFrame(() => void turnOver().then(done)));

/** How often the browser is left to draw what has been rendered, in milliseconds. */
const EVERY = 50;
let drawn = 0;

/** Lets the table render, and now and then waits until it is drawn. */
async function settle(): Promise<void> {
  if (performance.now() - drawn < EVERY) return turnOver();
  await frame();
  drawn = performance.now();
}

/** How long the table is given to show a position, in milliseconds. */
const PATIENCE = 20_000;

const isRole = (ink: string) =>
  getComputedStyle(document.documentElement).getPropertyValue(`--role-${ink}`) !== '';

/** Puts a fault into a copy of a recording. A lost drawing is done while playing. */
export function broken(recording: Case, fault: Fault): Case {
  const turns = structuredClone(recording.turns);
  if (fault === 'digest') {
    const [turn] = turns;
    if (turn) turn.digest = `${turn.digest.slice(0, 8)}00000000`;
  } else if (fault === 'touch') {
    const touch = turns.flatMap((turn) => turn.do).find((step) => typeof step !== 'number');
    if (touch) [touch[1], touch[2]] = [-1000, -1000];
  }
  return { ...recording, turns };
}

/** The touch of a finger, and whether the app has sent something for it. */
interface Touched {
  panel: number;
  at: Pos;
  sent: boolean;
}

class Sitting {
  #stage: Stage;
  #judge: Judge;
  #painter = new Painter(isRole);
  #table: Table | undefined;
  #session = 0;
  #loseDrawings: boolean;
  #touched: Touched | undefined;
  /** Where the panels were when they were last looked at. */
  #layout = '';

  constructor(stage: Stage, judge: Judge, loseDrawings: boolean) {
    this.#stage = stage;
    this.#judge = judge;
    this.#loseDrawings = loseDrawings;
    stage.engine.watch(
      (op, argument) => this.#sent(op, argument),
      (result) => this.#answered(result),
    );
  }

  get view(): View {
    const view = this.#table?.state.value.view;
    if (!view) throw new Stuck('the table shows no position');
    return view;
  }

  /** Compares what the app sends for a finger. A pick is of a place just beside it. */
  #sent(op: string, argument: object) {
    const touched = this.#touched;
    if (!touched || (op !== 'touch' && op !== 'pick')) return;
    touched.sent = true;
    const sent = argument as { panel: number; x: number; y: number };
    if (sent.panel !== touched.panel || (op === 'touch' && !isClose(sent, touched.at))) {
      this.#judge.fail(['touch'], 'the app sent another touch than the finger made');
    }
  }

  /** Reads an answer as strictly as the app describes it, or throws. Then judges its scene. */
  #answered(result: unknown) {
    if ((result as { is?: unknown } | null)?.is !== 'view') return;
    const answer = result as Results['view'];
    if (this.#loseDrawings && answer.view.scene.drawings.length) {
      answer.view.scene.drawings = [];
      this.#loseDrawings = false;
    }
    results.view.read(answer, 'answer');
    const problem = this.#painter.problem(answer.view.scene);
    if (problem) this.#judge.fail(['display'], problem);
  }

  async open(recording: Case): Promise<void> {
    const { engine, holder } = this.#stage;
    const { game, options, chance } = recording;
    const opened = (await engine.request('open', {
      game: { pack: game },
      options,
      chance,
    })) as Results['view'];
    this.#session = opened.session;
    // Nothing is stored, so there is nothing to restore from either.
    const stored = { key: 'test', name: opened.name, game, over: false, updated: 0 };
    this.#table = new Table(engine, null, { ...stored, save: undefined as unknown as Save });
    render(<TableView game={this.#table} />, holder);
    // The table is laid out, and follows its game, only after it has been drawn once.
    await frame();
    await frame();
    await this.#table.start(opened);
    await this.#show();
    this.#judge.shown = true;
  }

  /** Says which panel cannot be seen whole. Only looks again when something has moved. */
  #covered(table: Element): string {
    const placed = measure(table);
    const { scrollHeight } = document.documentElement;
    const boxes = placed.map(({ box }) => [box.left + scrollX, box.top + scrollY, box.width]);
    const layout = [scrollHeight, ...boxes.flat().map(Math.round)].join(' ');
    if (layout === this.#layout) return '';
    this.#layout = layout;
    const hidden = placed.find(({ panel }) => !isInSight(table, panel));
    return hidden ? `panel ${hidden.panel} cannot be seen whole` : '';
  }

  /** Waits until the app has carried out what was done and the table shows the result. */
  async #show(): Promise<void> {
    const table = this.#table;
    if (!table) return;
    const { holder, engine, stop } = this.#stage;
    let deadline = performance.now() + PATIENCE;
    while (performance.now() < deadline) {
      await settle();
      stop.throwIfAborted();
      if (engine.failure) throw engine.failure;
      const { view, busy } = table.state.value;
      // An engine that works long is not a table that does not show.
      if (busy) deadline = performance.now() + PATIENCE;
      if (busy || !view) continue;
      if (view.passTo !== null) {
        if (holder.querySelector('.pass')) return;
        continue;
      }
      const main = holder.querySelector<HTMLElement>('main.table');
      if (main?.dataset.revision !== String(view.revision)) continue;
      if (!main.querySelector('svg[data-panel="0"]')) continue;
      const problem = this.#painter.unpainted(main) || this.#covered(main);
      if (problem) this.#judge.fail(['display'], problem);
      return;
    }
    throw new Stuck('the position is not shown');
  }

  async #press(button: HTMLButtonElement | null | undefined, what: string): Promise<void> {
    if (!button || button.disabled) throw new Stuck(`there is no button for ${what}`);
    if (!press(button)) throw new Stuck(`the button for ${what} cannot be reached`);
    await this.#show();
  }

  async step(step: Step): Promise<void> {
    const { holder } = this.#stage;
    if (this.view.passTo !== null) {
      await this.#press(holder.querySelector('.pass button.main'), 'passing the device on');
    }
    if (typeof step === 'number') {
      const at = this.view.choices.findIndex((choice) => choice.number === step);
      const label = this.view.choices[at]?.label;
      if (label === undefined) throw new Stuck(`choice ${step} is not offered`);
      const button = holder.querySelectorAll<HTMLButtonElement>('.choices ul button')[at];
      if (button?.textContent !== label) throw new Stuck(`choice ${step} has another name`);
      await this.#press(button, `choice ${step}`);
      return;
    }
    await this.#touch(step);
  }

  async #touch(step: Exclude<Step, number>): Promise<void> {
    const table = this.#stage.holder.querySelector('main.table');
    if (!table) throw new Stuck('there is no table to touch');
    const [panel, x, y] = step;
    const at = { x, y };
    if (!turnsBack(measure(table), panel, at)) {
      this.#judge.fail(['touch'], 'a point on the screen turns back into another position');
    }
    const reached = reach(table, panel, at);
    if (!reached) throw new Stuck('a touch cannot be brought onto the screen');
    const shown = shownAt(table, panel, reached.point);
    if (!shown || !isClose(shown, at)) {
      this.#judge.fail(['touch'], 'the screen shows another position where the finger goes');
    }
    const touched: Touched = { panel, at, sent: false };
    this.#touched = touched;
    tap(reached);
    await this.#show();
    if (!touched.sent) throw new Stuck('the app did nothing with a touch');
  }

  async compare(wanted: string): Promise<void> {
    const request = { session: this.#session };
    const result = (await this.#stage.engine.request('digest', request)) as { digest: string };
    this.#judge.digest(result.digest, wanted);
  }

  /** Gives the session back and takes the table off the screen. */
  async leave(): Promise<void> {
    await this.#table?.leave();
    this.#table = undefined;
    render(null, this.#stage.holder);
  }
}

async function replay(sitting: Sitting, recording: Case, stage: Stage, judge: Judge) {
  await sitting.open(recording);
  await sitting.compare(recording.start);
  for (const [at, turn] of recording.turns.entries()) {
    const number = at + 1;
    judge.part = `move ${number}`;
    stage.turn(number, recording.turns.length);
    for (const step of turn.do) await sitting.step(step);
    if (sitting.view.decisions !== number) throw new Stuck('the touches did not make one move');
    await sitting.compare(turn.digest);
  }
  judge.part = '';
  if (recording.problem !== undefined) throw new Stuck(recording.problem);
  const { over, status } = sitting.view;
  if (over !== recording.end.over || status !== recording.end.status) {
    judge.fail(['match'], `ends with "${status}", expected "${recording.end.status}"`);
  }
}

/** Plays one recording and judges it. Nothing comes back if the test was stopped. */
export async function play(
  recording: Case,
  stage: Stage,
  fault: Fault | null,
): Promise<Outcome | null> {
  const judge = new Judge(recording);
  const sitting = new Sitting(stage, judge, fault === 'drawing');
  const uncaught = (event: ErrorEvent | PromiseRejectionEvent) => {
    // Without an error it is only a notice of the browser, such as one about resizing.
    const error: unknown = 'reason' in event ? event.reason : event.error;
    if (!error) return;
    const message = error instanceof Error ? error.message : JSON.stringify(error);
    judge.fail(['display'], `the page reported: ${message}`);
  };
  addEventListener('error', uncaught);
  addEventListener('unhandledrejection', uncaught);
  try {
    await replay(sitting, fault ? broken(recording, fault) : recording, stage, judge);
  } catch (error) {
    if (!stage.stop.aborted) {
      if (error instanceof Stuck || error instanceof EngineError) judge.stuck(error.message);
      else {
        judge.crashed(error instanceof Error ? error.message : String(error));
        // Whatever broke may still be in the engine. One that was lost has been replaced.
        if (!(error instanceof EngineLost)) stage.engine.stop();
      }
    }
  } finally {
    await sitting.leave();
    removeEventListener('error', uncaught);
    removeEventListener('unhandledrejection', uncaught);
    scrollTo(0, 0);
  }
  return stage.stop.aborted ? null : judge.outcome;
}
