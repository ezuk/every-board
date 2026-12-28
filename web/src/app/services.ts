/** What all screens share: the engine, the library that comes with the app and opened files. */
import { EngineClient, type Port } from '../engine/client.ts';
import type { Listing, Origin, Picture, Results, Seat, TextFile } from '../engine/protocol.ts';
import { sort, type Opened } from './files.ts';
import { navigate, route } from './navigation.ts';
import { address } from './route.ts';
import { seed } from './table.ts';
import { storage, type Stored } from './storage.ts';
import { EVERYTHING, index, type Filter, type Indexed } from './search.ts';
import { Store } from './store.ts';

/** The folder of this release's games and pictures. */
const DATA = new URL(__DATA__, document.baseURI);
const TOGETHER = 48;

export const startWorker = (): Port =>
  new Worker(new URL('../engine/worker.ts', import.meta.url), {
    type: 'module',
  }) as unknown as Port;

/** Where the engine reads the games from. */
export const PACK = new URL('pack.json', DATA).href;

export const engine = new EngineClient(startWorker, PACK);

/** Whether the engine has been working long enough for the player to be offered to stop it. */
export const slow = new Store(false);
engine.onSlow = (value) => slow.set(value);

export interface Library {
  games: Indexed;
  /** The identifier of a good first game. */
  first: string;
  /** Games that many people know, to show before all others. */
  known: Indexed;
  failed: boolean;
}

export const library = new Store<Library>({ games: [], first: '', known: [], failed: false });
export const filter = new Store<Filter>(EVERYTHING);

async function json<T>(name: string): Promise<T> {
  const response = await fetch(new URL(name, DATA));
  if (!response.ok) throw new Error(`${name}: ${response.status}`);
  return (await response.json()) as T;
}

export async function loadLibrary(): Promise<void> {
  try {
    const { games, first, known } = await json<{
      games: Listing[];
      first: string;
      known: string[];
    }>('library.json');
    const all = index(games);
    const byId = new Map(all.map((each) => [each.game.id, each]));
    library.set({
      games: all,
      first,
      known: known.flatMap((id) => byId.get(id) ?? []),
      failed: false,
    });
  } catch {
    library.change({ failed: true });
  }
}

const pages = new Map<number, Promise<(Picture | null)[]>>();

/** The picture of the game at a place in the library. */
export async function picture(at: number): Promise<Picture | null> {
  const number = Math.floor(at / TOGETHER);
  let page = pages.get(number);
  if (!page) {
    page = json<(Picture | null)[]>(`pictures/${number}.json`);
    pages.set(number, page);
    page.catch(() => pages.delete(number));
  }
  return (await page)[at % TOGETHER] ?? null;
}

/** A game file that the player has opened. It is kept in memory only. */
export interface Own {
  file: TextFile;
  definitions: TextFile[];
}

export const own = new Store<Own | null>(null);
/** Why a file could not be opened. */
export const complaint = new Store('');

/** A session that was just opened and waits for the table to take it over. */
export interface Handed {
  stored: Stored;
  opened?: Results['view'];
  /** Set for a tutorial, which is never stored: opens it afresh. */
  again?: () => Promise<Results['view']>;
}

export const handover = new Map<string, Handed>();

const newKey = () => seed().slice(0, 32);

/** The options and the ruleset to play a game with. */
export interface Selection {
  options: string[];
  ruleset: number | null;
}

/** A game the way its author wrote it. */
export const PLAIN: Selection = { options: [], ruleset: null };

/** Who plays unless the player says otherwise: a person against the computer. */
export const usual = (players: number): Seat[] =>
  Array.from({ length: players }, (_, at) => (at === 0 ? 'human' : 'computer'));

/** Sets up a game and shows its table, unless the player has gone elsewhere in the meantime. */
export async function play(
  origin: Origin,
  selection: Selection,
  seats: Seat[],
  replace = false,
): Promise<void> {
  const from = address(route.value);
  const opened = await engine.send('open', { game: origin, ...selection, seats, seed: seed() });
  await show(from, origin, opened, replace);
}

/** Sets up a tutorial of a game and shows its table. */
export async function learn(origin: Origin, selection: Selection, replace = false): Promise<void> {
  const from = address(route.value);
  const again = () => engine.send('learn', { game: origin, ...selection, seed: seed() });
  await show(from, origin, await again(), replace, again);
}

async function show(
  /** Where the player was when the game was asked for. */
  from: string,
  origin: Origin,
  opened: Results['view'],
  replace: boolean,
  again?: Handed['again'],
): Promise<void> {
  const { name, session } = opened;
  const { save } = await engine.send('save', { session });
  if (address(route.value) !== from) {
    await engine.send('close', { session });
    return;
  }
  // The address of a tutorial says what it was, for when the page has been left.
  const key = (again ? 'learn-' : '') + newKey();
  const game = 'pack' in origin ? origin.pack : null;
  const stored = { key, name, game, save, over: false, updated: Date.now() };
  handover.set(key, again ? { stored, opened, again } : { stored, opened });
  navigate({ screen: 'table', key }, replace);
}

export function take(opened: Opened): void {
  complaint.set('');
  switch (opened.is) {
    case 'problem':
      complaint.set(opened.message);
      return;
    case 'game':
      own.set({ file: opened.file, definitions: opened.definitions });
      break;
    case 'definitions': {
      const before = own.value;
      if (!before) {
        complaint.set('Choose the .lud file together with its .def files.');
        return;
      }
      const names = new Set(opened.definitions.map(({ name }) => name));
      const kept = before.definitions.filter(({ name }) => !names.has(name));
      own.set({ file: before.file, definitions: [...kept, ...opened.definitions] });
      break;
    }
    case 'save': {
      const { save } = opened;
      const key = newKey();
      const game = 'pack' in save.game ? save.game.pack : null;
      const stored = { key, name: save.name, game, save, over: false, updated: Date.now() };
      handover.set(key, { stored });
      navigate({ screen: 'table', key });
      return;
    }
  }
  navigate({ screen: 'file' });
}

export const takeText = (text: string, name = 'Pasted game.lud') => take(sort([{ name, text }]));

/** Games in progress, for the library. */
export const stored = new Store<Stored[]>([]);

export async function loadStored(): Promise<void> {
  try {
    stored.set(await storage.all());
  } catch {
    stored.set([]);
  }
}
