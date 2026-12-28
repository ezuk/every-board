/**
 * What the engine answers, as `crates/ludii-app` writes it. A test reads every example in
 * `fixtures/protocol` with these descriptions, so that a change in Rust shows.
 */
import {
  either,
  flag,
  list,
  nullable,
  number,
  object,
  oneOf,
  optional,
  table,
  text,
  type Infer,
  type Schema,
} from './schema.ts';

const pos = object({ x: number, y: number });
const stroke = object({ ink: text, width: number, dash: optional(oneOf('dashed', 'dotted')) });
const path = object({ path: text, fill: optional(text), stroke: optional(stroke) });
const writing = object({
  text,
  at: pos,
  size: number,
  ink: text,
  rim: optional(text),
  bold: optional(flag),
});
const shape = either(path, writing);

/** The world of colours that the games of a family share. The styles colour what is around it. */
const world = text;
/** What each colour is by night. */
const night = table(text);

/** A picture of a board, for the library and for games in progress. */
const picture = object({
  width: number,
  height: number,
  shapes: list(shape),
  world: optional(world),
  night: optional(night),
  grained: optional(list(number)),
  bare: optional(flag),
  /** The run of shapes that are pieces, and how thick those are. */
  raised: optional(object({ first: number, count: number, height: number })),
});

/** `body` is the number of the shape that light falls on. */
const drawing = object({ name: text, shapes: list(shape), body: optional(number) });
const sprite = object({
  drawing: text,
  at: pos,
  size: number,
  turn: optional(number),
  from: optional(object({ panel: number, at: pos })),
});
const spot = object({
  at: pos,
  reach: number,
  label: text,
  use: oneOf('none', 'picked', 'open', 'instead'),
  occupied: optional(flag),
});
const panel = object({
  kind: oneOf('board', 'hand', 'dice', 'deck'),
  owner: number,
  label: text,
  width: number,
  height: number,
  backdrop: optional(list(shape)),
  /** The numbers of the shapes of the backdrop that the board is made of. */
  grained: optional(list(number)),
  bare: optional(flag),
  under: list(shape),
  pieces: list(sprite),
  over: list(shape),
  spots: list(spot),
});
const scene = object({
  complete: flag,
  world: optional(world),
  night: optional(night),
  /** How many times the board can be enlarged when it fills a small phone. */
  zoom: number,
  panels: list(panel),
  drawings: list(drawing),
});

const seat = oneOf('human', 'computer');
const player = object({
  number,
  name: text,
  colour: text,
  /** A piece of the player, in a square from -0.5 to 0.5, where the colour is not theirs alone. */
  token: optional(list(shape)),
  seat,
  score: nullable(number),
  scoreSuffix: optional(text),
  playing: flag,
  rank: nullable(number),
});
/** What a tutorial says and offers beside the board. */
const lesson = object({
  step: oneOf('welcome', 'piece', 'play', 'waiting', 'over', 'ends', 'win', 'missed', 'won',
    'shown', 'done'),
  heading: text,
  lines: list(text),
  quote: optional(nullable(object({ text, from: text }))),
  buttons: list(
    object({ act: oneOf('next', 'ending', 'again', 'reveal', 'play', 'leave'), label: text, main: flag }),
  ),
  goals: list(object({ label: text, done: flag })),
});
const view = object({
  revision: number,
  status: text,
  notes: list(text),
  mover: nullable(number),
  /** The only person at the table, if all others are computers. */
  you: nullable(number),
  over: flag,
  computer: flag,
  /** Why no player can be the computer, if so. */
  computerRefusal: optional(nullable(text)),
  players: list(player),
  passTo: nullable(number),
  scene,
  choices: list(object({ number, label: text })),
  picked: flag,
  canUndo: flag,
  canRedo: flag,
  decisions: number,
  lesson: optional(lesson),
});

const file = object({ name: text, text });
const origin = either(
  object({ pack: text }),
  object({ own: object({ file, definitions: list(file) }) }),
);
const save = object({
  version: number,
  name: text,
  game: origin,
  options: list(text),
  ruleset: nullable(number),
  seats: list(seat),
  map: text,
  dice: text,
  decisions: list(object({ choices: list(number), notation: text })),
});

const listing = object({
  id: text,
  name: text,
  aliases: optional(list(text)),
  kind: text,
  summary: text,
  players: number,
  world,
});

const about = object({
  aliases: list(text),
  description: text,
  rules: text,
  origin: text,
  date: text,
  author: text,
  publisher: text,
  credit: text,
  sources: list(object({ text, link: optional(text) })),
});

const failure = object({
  kind: oneOf(
    'request',
    'stale',
    'missing',
    'refused',
    'text',
    'unsupported',
    'tooMuch',
    'cancelled',
    'broken',
  ),
  message: text,
  stage: optional(text),
  file: optional(text),
  line: optional(number),
  column: optional(number),
  definition: optional(text),
});

const page = object({
  is: oneOf('page'),
  name: text,
  players: number,
  about,
  options: list(
    object({
      heading: text,
      items: list(object({ id: text, label: text, description: text })),
      chosen: number,
    }),
  ),
  rulesets: list(object({ number, name: text })),
  ruleset: nullable(number),
  text,
  problem: optional(failure),
});

export const results = {
  hello: object({
    is: oneOf('hello'),
    engine: text,
    origin: text,
    games: number,
  }),
  library: object({ is: oneOf('library'), games: list(listing), first: optional(text) }),
  page,
  view: object({ is: oneOf('view'), session: number, name: text, view }),
  /** `done` says that the computer has nothing left to find out. */
  thinking: object({ is: oneOf('thinking'), playouts: number, done: flag }),
  save: object({ is: oneOf('save'), save, picture: optional(picture) }),
  history: object({ is: oneOf('history'), turns: list(object({ player: number, label: text })) }),
  recall: object({ is: oneOf('recall'), scene }),
  report: object({ is: oneOf('report'), name: text, text }),
  done: object({ is: oneOf('done') }),
};

/** An answer whose result is read by `result`. */
export function reply<T>(result: Schema<T>) {
  return object({
    v: number,
    request: nullable(number),
    ok: flag,
    result: optional(result),
    error: optional(failure),
  });
}

export type Pos = Infer<typeof pos>;
export type Shape = Infer<typeof shape>;
export type Picture = Infer<typeof picture>;
export type Drawing = Infer<typeof drawing>;
export type Sprite = Infer<typeof sprite>;
export type Spot = Infer<typeof spot>;
export type Panel = Infer<typeof panel>;
export type Night = Infer<typeof night>;
export type Scene = Infer<typeof scene>;
export type Seat = Infer<typeof seat>;
export type Player = Infer<typeof player>;
export type View = Infer<typeof view>;
export type Lesson = Infer<typeof lesson>;
export type Origin = Infer<typeof origin>;
export type TextFile = Infer<typeof file>;
export type Save = Infer<typeof save>;
export type Listing = Infer<typeof listing>;
export type About = Infer<typeof about>;
export type Page = Infer<typeof page>;
export type Failure = Infer<typeof failure>;
export type Turn = Infer<typeof results.history>['turns'][number];
export type Results = { [K in keyof typeof results]: Infer<(typeof results)[K]> };

/** Each command, what goes with it, and the kind of result it has. */
export interface Commands {
  hello: [Record<string, never>, 'hello'];
  library: [Record<string, never>, 'library'];
  page: [{ game: Origin; options: string[]; ruleset: number | null }, 'page'];
  open: [
    { game: Origin; options: string[]; ruleset: number | null; seats: Seat[]; seed: string },
    'view',
  ];
  restore: [{ save: Save }, 'view'];
  /** Opens a game as a tutorial. */
  learn: [
    { game: Origin; options: string[]; ruleset: number | null; seed: string },
    'view',
  ];
  coach: [Which & { act: 'next' | 'ending' | 'again' | 'reveal' }, 'view'];
  close: [{ session: number }, 'done'];
  view: [{ session: number; coordinates?: boolean }, 'view'];
  /** `reach` is how far around the point the finger reaches, in the units of the panel. */
  touch: [Which & { panel: number; x: number; y: number; reach: number }, 'view'];
  pick: [Which & { panel: number; spot: number }, 'view'];
  play: [Which & { choice: number }, 'view'];
  look: [Which, 'view'];
  undo: [Which, 'view'];
  redo: [Which, 'view'];
  restart: [Which & { seed: string }, 'view'];
  seats: [Which & { seats: Seat[] }, 'view'];
  think: [Which & { seed: string; work: number; finish?: boolean }, 'thinking' | 'view'];
  save: [{ session: number }, 'save'];
  history: [{ session: number }, 'history'];
  recall: [{ session: number; decisions: number }, 'recall'];
  report: [Subject & { app: string; words: string }, 'report'];
}

/** What a report of a problem is about: a session, a save that cannot go on, or another game. */
export interface Subject {
  session?: number;
  save?: Save;
  game?: Origin;
  options?: string[];
  ruleset?: number | null;
  /** What the app said about it. */
  trouble?: string;
}

export interface Which {
  session: number;
  revision?: number;
}

export type Op = keyof Commands;
export type Argument<O extends Op> = Commands[O][0];
export type Result<O extends Op> = Results[Commands[O][1]];
