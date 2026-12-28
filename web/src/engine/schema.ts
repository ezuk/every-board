/** Small descriptions of JSON values, which give both a type and a strict check of it. */

export interface Schema<T> {
  /** Returns the value, or throws with the path of the first part that does not fit. */
  read(value: unknown, path: string): T;
  /** Whether an object may leave the field out. */
  readonly optional?: boolean;
}

export type Infer<S> = S extends Schema<infer T> ? T : never;

const shown = (value: unknown) =>
  value === undefined ? 'nothing' : JSON.stringify(value).slice(0, 80);

function wrong(path: string, expected: string, value: unknown): never {
  throw new Error(`${path}: expected ${expected}, found ${shown(value)}`);
}

function primitive<T>(kind: 'string' | 'number' | 'boolean'): Schema<T> {
  return {
    read: (value, path) => (typeof value === kind ? (value as T) : wrong(path, kind, value)),
  };
}

export const text = primitive<string>('string');
export const number = primitive<number>('number');
export const flag = primitive<boolean>('boolean');

export function oneOf<const T extends readonly string[]>(...words: T): Schema<T[number]> {
  return {
    read: (value, path) =>
      words.includes(value as string) ? (value as T[number]) : wrong(path, words.join('|'), value),
  };
}

export function nullable<T>(of: Schema<T>): Schema<T | null> {
  return { read: (value, path) => (value === null ? null : of.read(value, path)) };
}

export function optional<T>(of: Schema<T>): Schema<T> & { optional: true } {
  return { optional: true, read: (value, path) => of.read(value, path) };
}

export function list<T>(of: Schema<T>): Schema<T[]> {
  return {
    read: (value, path) =>
      Array.isArray(value)
        ? value.map((item, at) => of.read(item, `${path}[${at}]`))
        : wrong(path, 'a list', value),
  };
}

/** An object with any names, whose values are all of one kind. */
export function table<T>(of: Schema<T>): Schema<Record<string, T>> {
  return {
    read(value, path) {
      if (typeof value !== 'object' || value === null || Array.isArray(value)) {
        return wrong(path, 'an object', value);
      }
      for (const [key, item] of Object.entries(value)) of.read(item, `${path}.${key}`);
      return value as never;
    },
  };
}

type Fields = Record<string, Schema<unknown>>;
type Optional<F extends Fields> = {
  [K in keyof F]: F[K] extends { optional: true } ? K : never;
}[keyof F];
type Shaped<F extends Fields> = { [K in Exclude<keyof F, Optional<F>>]: Infer<F[K]> } & {
  [K in Optional<F>]?: Infer<F[K]>;
};

/** An object with exactly these fields. */
export function object<F extends Fields>(
  fields: F,
): Schema<{ [K in keyof Shaped<F>]: Shaped<F>[K] }> {
  return {
    read(value, path) {
      if (typeof value !== 'object' || value === null || Array.isArray(value)) {
        return wrong(path, 'an object', value);
      }
      const found = value as Record<string, unknown>;
      for (const key of Object.keys(found)) {
        if (!Object.hasOwn(fields, key)) wrong(`${path}.${key}`, 'no such field', found[key]);
      }
      for (const [key, field] of Object.entries(fields)) {
        if (Object.hasOwn(found, key)) field.read(found[key], `${path}.${key}`);
        else if (!field.optional) wrong(`${path}.${key}`, 'the field', undefined);
      }
      return value as never;
    },
  };
}

/** The first of these that fits. */
export function either<A, B>(a: Schema<A>, b: Schema<B>): Schema<A | B> {
  return {
    read(value, path) {
      try {
        return a.read(value, path);
      } catch {
        return b.read(value, path);
      }
    },
  };
}
