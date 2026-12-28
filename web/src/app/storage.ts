/** Games in progress, kept in IndexedDB on this device. The save itself comes from Rust. */
import type { Picture, Save } from '../engine/protocol.ts';

export interface Stored {
  key: string;
  name: string;
  /** The game in the library, or null for a file of the player's own. */
  game: string | null;
  save: Save;
  /** The board as it stands. Games stored by an older version have none. */
  picture?: Picture | undefined;
  over: boolean;
  updated: number;
}

/** Whether a value looks like a saved game. Rust checks the rest when it restores it. */
export function isSave(value: unknown): value is Save {
  const { version, name, game, decisions } = (value ?? {}) as { [K in keyof Save]?: unknown };
  return (
    typeof version === 'number' &&
    typeof name === 'string' &&
    typeof game === 'object' &&
    game !== null &&
    Array.isArray(decisions)
  );
}

const DATABASE = 'every-board';
const GAMES = 'games';

function wait<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error ?? new Error('Storage failed'));
  });
}

let database: Promise<IDBDatabase> | undefined;

function open(): Promise<IDBDatabase> {
  if (!database) {
    const request = indexedDB.open(DATABASE, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(GAMES, { keyPath: 'key' });
    database = wait(request);
    database.catch(() => (database = undefined));
  }
  return database;
}

async function attempt<T>(mode: IDBTransactionMode, act: (store: IDBObjectStore) => IDBRequest<T>) {
  const transaction = (await open()).transaction(GAMES, mode);
  const done = new Promise<void>((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onabort = () => reject(transaction.error ?? new Error('Storage failed'));
  });
  const [result] = await Promise.all([wait(act(transaction.objectStore(GAMES))), done]);
  return result;
}

/** Tries twice, because browsers close databases, for example while a phone does something else. */
async function run<T>(mode: IDBTransactionMode, act: (store: IDBObjectStore) => IDBRequest<T>) {
  try {
    return await attempt(mode, act);
  } catch {
    database?.then((old) => old.close()).catch(() => {});
    database = undefined;
    return attempt(mode, act);
  }
}

export const storage = {
  /** Every game, the last played first. */
  async all(): Promise<Stored[]> {
    const games = await run('readonly', (store) => store.getAll() as IDBRequest<Stored[]>);
    return games.sort((a, b) => b.updated - a.updated);
  },
  get: (key: string) =>
    run('readonly', (store) => store.get(key) as IDBRequest<Stored | undefined>),
  put: (game: Stored) => run('readwrite', (store) => store.put(game)),
  remove: (key: string) => run('readwrite', (store) => store.delete(key)),
  clear: () => run('readwrite', (store) => store.clear()),
};
