// Runs the all-games test through the WASM engine in Node, as the website does in a browser.
// docs/TESTING.md describes the test.
//
// Usage: node tools/dev/wasm-tests.mjs <engine> <pack.json> <tests> <report> [--break digest|touch|drawing]
//
// <engine> is a folder that `TESTING=1 tools/build.sh web` wrote, normally web/engine. JOBS limits
// how many recordings run at once, each in a Worker with an engine of its own.

import { appendFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { isMainThread, parentPort, Worker, workerData } from "node:worker_threads";

const FORMAT = 2;
const FAULTS = ["digest", "touch", "drawing"];
/** How often a recording may be started without an outcome before it counts as failed. */
const TRIES = 2;

/** The 64-bit FNV-1a hash, as the test pack writes it. Worked out in two halves of 32 bits. */
function digestOf(bytes) {
  let [high, low] = [0xcbf29ce4, 0x84222325];
  for (const byte of bytes) {
    low = (low ^ byte) >>> 0;
    const product = low * 0x1b3;
    high = (high * 0x1b3 + Math.floor(product / 2 ** 32) + low * 0x100) % 2 ** 32;
    low = product % 2 ** 32;
  }
  return [high, low].map((half) => half.toString(16).padStart(8, "0")).join("");
}

// ---- Playing one recording, in a Worker ----

/** Something the test expects to be able to go wrong: the engine refuses, or a step cannot be done. */
class Refusal extends Error {}

/** What an app keeps of the scenes it has been sent, which is what it needs to paint the next. */
class Kept {
  drawings = new Set();
  backdrops = new Set();

  /** Takes in a scene, and says what could not be painted. */
  paint(scene) {
    if (scene.complete) {
      this.drawings.clear();
      this.backdrops.clear();
    }
    scene.drawings.forEach((drawing) => this.drawings.add(drawing.name));
    if (scene.panels.length === 0) return "there is nothing to paint";
    return scene.panels.map((panel, number) => this.panel(panel, number)).find(Boolean) ?? "";
  }

  panel(panel, number) {
    const isNumber = (value) => typeof value === "number";
    const isPlaced = ({ at }) => isNumber(at?.x) && isNumber(at.y);
    if (!isNumber(panel.width) || !isNumber(panel.height)) return `panel ${number} has no size`;
    if (panel.backdrop) this.backdrops.add(number);
    if (!this.backdrops.has(number)) return `panel ${number} has no backdrop`;
    const unknown = panel.pieces.find((piece) => !this.drawings.has(piece.drawing));
    if (unknown) return `there is no drawing "${unknown.drawing}"`;
    const nowhere = panel.pieces.find((piece) => !isPlaced(piece));
    if (nowhere) return `the piece "${nowhere.drawing}" is nowhere`;
    if (panel.spots.some((spot) => !isPlaced(spot) || !spot.label)) {
      return `a spot of panel ${number} has no place or label`;
    }
    return "";
  }
}

/** One recording being played in the engine. */
class Table {
  requests = 0;
  session = undefined;
  view = undefined;
  kept = new Kept();

  constructor(engine, protocol, test, loseDrawings) {
    Object.assign(this, { engine, protocol, test, loseDrawings });
    const { game, recording } = test;
    this.outcome = { game, recording, match: true, touch: true, display: true, problem: "", views: "" };
  }

  note(problem) {
    this.outcome.problem ||= problem;
  }

  /** Plays the recording and judges it. An engine that breaks down throws anything but a Refusal. */
  run() {
    const { outcome } = this;
    const played = this.attempt(() => this.play());
    const closed = this.attempt(() => this.close());
    const problem = played ?? closed;
    if (problem) {
      // A recording that stops early has been shown, matched and touched no further.
      outcome.match = false;
      outcome.touch = false;
      outcome.display &&= this.view !== undefined;
      this.note(problem);
    }
    return outcome;
  }

  /** Does something and returns what was refused, if anything was. */
  attempt(action) {
    try {
      action();
    } catch (error) {
      if (!(error instanceof Refusal)) throw error;
      return error.message;
    }
  }

  close() {
    if (this.session !== undefined) this.ask("close", { session: this.session });
  }

  play() {
    const { game, options, ruleset, chance, start, turns, problem, end } = this.test;
    this.show("open", { game: { pack: game }, options, ruleset, chance });
    this.compare(start, "the opening");
    turns.forEach((turn, number) => this.turn(turn, number + 1));
    if (problem) throw new Refusal(problem);
    const { over, status } = this.view;
    if (over !== end.over || status !== end.status) {
      this.outcome.match = false;
      this.note(`ends with "${status}", expected "${end.status}"`);
    }
  }

  turn(turn, number) {
    try {
      turn.do.forEach((step) => this.step(step));
      if (this.view.decisions !== number) throw new Refusal("the touches did not make one move");
    } catch (error) {
      if (error instanceof Refusal) error.message = `move ${number}: ${error.message}`;
      throw error;
    }
    this.compare(turn.digest, `move ${number}`);
  }

  step(step) {
    const { session } = this;
    if (this.view.passTo != null) this.show("look", { session });
    if (Array.isArray(step)) {
      const [panel, x, y] = step;
      this.show("touch", { session, panel, x, y });
    } else if (this.view.choices.some((choice) => choice.number === step)) {
      this.show("play", { session, choice: step });
    } else {
      throw new Refusal(`choice ${step} is not offered`);
    }
  }

  /** The first half of a digest stands for the move that was made, which is another one if the touches went wrong. */
  compare(wanted, when) {
    const { digest } = this.ask("digest", { session: this.session });
    if (digest.slice(0, 8) !== wanted.slice(0, 8)) {
      this.outcome.touch = false;
      this.note(`${when}: another move was made`);
    }
    if (digest !== wanted) {
      this.outcome.match = false;
      this.note(`${when}: the position has another digest`);
    }
  }

  ask(op, command) {
    this.requests += 1;
    const request = JSON.stringify({ ...command, v: this.protocol, request: this.requests, op });
    const text = this.engine.answer(request);
    this.keep(text);
    const answer = JSON.parse(text);
    if (!answer.ok) throw new Refusal(`${op}: ${answer.error.message}`);
    return answer.result;
  }

  /** Adds the view in an answer to the digest of all views, which `ludii tests same` compares. */
  keep(answer) {
    const at = answer.indexOf('"view":');
    if (at < 0) return;
    this.outcome.views = digestOf(Buffer.from(this.outcome.views + answer.slice(at)));
  }

  /** Sends a command that gives a new view, and paints it. */
  show(op, command) {
    ({ session: this.session, view: this.view } = this.ask(op, command));
    const { scene } = this.view;
    if (this.loseDrawings && scene.drawings.length > 0) {
      scene.drawings = [];
      this.loseDrawings = false;
    }
    const problem = this.kept.paint(scene);
    if (problem) {
      this.outcome.display = false;
      this.note(problem);
    }
  }
}

/** The outcome of a recording that ended the engine. */
function crashed({ game, recording }, problem) {
  return { game, recording, match: false, touch: false, display: false, problem, views: "" };
}

/** Plays the recordings that the main thread sends, one after another. */
async function work({ glue, wasm, pack, protocol }) {
  let engine;
  let instances = 0;
  /** An engine with a WASM instance of its own. */
  const instantiate = async () => {
    instances += 1;
    const bindings = await import(`${glue}?${instances}`);
    bindings.initSync({ module: wasm });
    return new bindings.Engine(pack);
  };
  parentPort.on("message", async ({ test, loseDrawings }) => {
    let outcome;
    try {
      engine ??= await instantiate();
      outcome = new Table(engine, protocol, test, loseDrawings).run();
    } catch (error) {
      // An instance that has trapped cannot be used again, so another takes its place.
      engine = undefined;
      outcome = crashed(test, `the engine broke down: ${error.message}`);
    }
    parentPort.postMessage(outcome);
  });
}

// ---- Running all of them, in the main thread ----

const key = ({ game, recording }) => `${game}\t${recording}`;

/** Reads the index and every test. Whatever is missing, changed or there twice is an error. */
function readTests(folder, pack) {
  const indexBytes = readFileSync(join(folder, "index.json"));
  const index = JSON.parse(indexBytes);
  if (index.format !== FORMAT) throw new Error("The test pack has another format. Write it again");
  if (digestOf(pack) !== index.pack) {
    throw new Error("The test pack was written for another game pack. Write it again");
  }
  const tests = index.files.flatMap(({ name, digest, recordings }) => {
    const bytes = readFileSync(join(folder, name));
    if (digestOf(bytes) !== digest) throw new Error(`${name} has been changed`);
    const lines = bytes.toString("utf8").split("\n").filter(Boolean);
    if (lines.length !== recordings) throw new Error(`${name} does not hold ${recordings} recordings`);
    return lines.map((line) => JSON.parse(line));
  });
  if (tests.length === 0 || tests.length !== index.recordings) {
    throw new Error(`The test pack holds ${tests.length} recordings, not ${index.recordings}`);
  }
  if (new Set(tests.map(key)).size !== tests.length) throw new Error("A recording is there twice");
  return { index, tests, digest: digestOf(indexBytes) };
}

/** Puts a fault into the first test that has something to break, and returns its number. */
function damage(tests, fault) {
  if (fault === "drawing") return tests.findIndex((test) => test.turns.length > 0);
  const breakable = {
    digest: (test) => test.turns.length > 0,
    touch: (test) => test.turns.some((turn) => turn.do.some(Array.isArray)),
  };
  const at = tests.findIndex(breakable[fault]);
  if (at >= 0 && fault === "digest") {
    // The second half stands for the position.
    const [turn] = tests[at].turns;
    turn.digest = `${turn.digest.slice(0, 8)}00000000`;
  } else if (at >= 0) {
    const touch = tests[at].turns.flatMap((turn) => turn.do).find(Array.isArray);
    [touch[1], touch[2]] = [-1000, -1000];
  }
  return at;
}

/** What an earlier run of the same tests and build left in the report. */
function readReport(report, header) {
  let text = existsSync(report) ? readFileSync(report, "utf8") : "";
  if (text.split("\n", 1)[0] !== header) {
    text = `${header}\n`;
    writeFileSync(report, text);
  }
  if (!text.endsWith("\n")) appendFileSync(report, "\n");
  const outcomes = [];
  const started = new Map();
  for (const line of text.split("\n").slice(1)) {
    let entry;
    try {
      entry = JSON.parse(line);
    } catch {
      continue; // A line that was cut off by an interruption.
    }
    if (entry.started === undefined) {
      outcomes.push(entry);
    } else {
      // A recording that the player stopped takes back its start.
      const starts = started.get(key(entry)) ?? 0;
      started.set(key(entry), Math.max(0, starts + (entry.started ? 1 : -1)));
    }
  }
  return { outcomes, started };
}

/** Runs tests in Workers and hands over each outcome. A Worker that ends is replaced. */
function runAll(tests, settings, starting, finished) {
  const jobs = Math.min(tests.length, Number(process.env.JOBS) || availableParallelism());
  const waiting = [...tests].reverse();
  const lane = () =>
    new Promise((done, failed) => {
      const worker = new Worker(fileURLToPath(import.meta.url), { workerData: settings });
      let current;
      let problem = "it stopped";
      const next = () => {
        current = waiting.pop();
        if (!current) return void worker.terminate().then(() => done());
        starting(current.test);
        worker.postMessage(current);
      };
      worker.on("message", (outcome) => {
        finished(outcome);
        next();
      });
      worker.on("error", (error) => (problem = error.message));
      worker.on("exit", () => {
        if (!current) return;
        finished(crashed(current.test, `the test ended the Worker: ${problem}`));
        lane().then(done, failed);
      });
      next();
    });
  return Promise.all(Array.from({ length: jobs }, lane));
}

/** Prints how many games and recordings pass each test, and says whether all of them do. */
function summary(index, tests, outcomes) {
  const byKey = new Map(outcomes.map((outcome) => [key(outcome), outcome]));
  let passed = true;
  for (const name of ["match", "display", "touch"]) {
    // A game passes when all of its recordings have run and passed.
    const byGame = new Map();
    let recordings = 0;
    for (const test of tests) {
      const good = byKey.get(key(test))?.[name] === true;
      if (good) recordings += 1;
      byGame.set(test.game, (byGame.get(test.game) ?? true) && good);
    }
    const games = [...byGame.values()].filter(Boolean).length;
    console.log(`${name.padEnd(8)}${String(games).padStart(5)} of ${index.games} games, ${recordings} of ${tests.length} recordings`);
    passed &&= recordings === tests.length;
  }
  for (const outcome of outcomes.filter((o) => !(o.match && o.display && o.touch)).slice(0, 10)) {
    console.log(`${outcome.game} ${outcome.recording}: ${outcome.problem}`);
  }
  return passed;
}

async function main() {
  const [engineFolder, packFile, folder, report, flag, fault, ...rest] = process.argv.slice(2);
  if (!report || rest.length > 0 || (flag && !(flag === "--break" && FAULTS.includes(fault)))) {
    console.error("Usage: node wasm-tests.mjs <engine> <pack.json> <tests> <report> [--break digest|touch|drawing]");
    return 2;
  }
  const wasm = readFileSync(join(engineFolder, "ludii_bg.wasm"));
  const glue = pathToFileURL(resolve(engineFolder, "ludii.js")).href;
  const pack = readFileSync(packFile);
  const { index, tests, digest } = readTests(folder, pack);
  const broken = fault ? damage(tests, fault) : -1;
  if (fault && broken < 0) throw new Error("No recording can be broken in this way");
  const build = digestOf(wasm);
  const header = JSON.stringify({ format: FORMAT, tests: digest, build, ...(fault && { fault }) });
  const { outcomes, started } = readReport(report, header);
  const finished = (outcome) => {
    outcomes.push(outcome);
    appendFileSync(report, `${JSON.stringify(outcome)}\n`);
  };
  const done = new Set(outcomes.map(key));
  const left = [];
  for (const [number, test] of tests.entries()) {
    if (done.has(key(test))) continue;
    if ((started.get(key(test)) ?? 0) >= TRIES) finished(crashed(test, "the test ended the program"));
    else left.push({ test, loseDrawings: fault === "drawing" && number === broken });
  }
  const starting = ({ game, recording }) =>
    appendFileSync(report, `${JSON.stringify({ game, recording, started: true })}\n`);
  await runAll(left, { glue, wasm, pack, protocol: index.protocol }, starting, finished);
  return summary(index, tests, outcomes) ? 0 : 1;
}

if (isMainThread) {
  try {
    process.exitCode = await main();
  } catch (error) {
    console.error(error.message);
    process.exitCode = 2;
  }
} else {
  await work(workerData);
}
