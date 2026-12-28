import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';

import { defineConfig, type Plugin } from 'vite';

const APPS = resolve(import.meta.dirname, '../target/apps');

/** `TESTING=1` builds the site with the page of the all-games test, apart from the release. */
const TESTING = !['', '0'].includes(process.env.TESTING ?? '');

/** Only the site's own files may be loaded, and nothing may be sent anywhere. */
const POLICY = [
  "default-src 'none'",
  "script-src 'self' 'wasm-unsafe-eval'",
  "style-src 'self'",
  "img-src 'self'",
  "font-src 'self'",
  "connect-src 'self'",
  "worker-src 'self'",
  "manifest-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
].join('; ');

/** The games and pictures of this build, and the list that the library shows first. */
function data(): Map<string, Buffer> {
  if (!existsSync(`${APPS}/pack.json`)) {
    throw new Error('Run "PROFILE=release tools/build.sh pack" first');
  }
  const pack = readFileSync(`${APPS}/pack.json`);
  const {
    games,
    first = '',
    known = [],
  } = JSON.parse(pack.toString()) as {
    games: Record<string, unknown>[];
    first?: string;
    known?: string[];
  };
  const listings = games.map((game) => ({ ...game, text: undefined }));
  const library = Buffer.from(JSON.stringify({ games: listings, first, known }));
  const files = new Map([
    ['pack.json', pack],
    ['library.json', library],
  ]);
  for (const name of readdirSync(`${APPS}/pictures`)) {
    files.set(`pictures/${name}`, readFileSync(`${APPS}/pictures/${name}`));
  }
  return files;
}

const digest = (parts: (string | Uint8Array)[]) => {
  const hash = createHash('sha256');
  for (const part of parts) hash.update(part);
  return hash.digest('hex').slice(0, 12);
};

/** Everything that the site is built from except the games. */
function sources(): Uint8Array[] {
  const inFolders = ['src', 'engine', 'public'].flatMap((folder) =>
    readdirSync(resolve(import.meta.dirname, folder), { recursive: true, withFileTypes: true })
      .filter((each) => each.isFile())
      .map((each) => `${each.parentPath}/${each.name}`)
      .sort(),
  );
  const besides = ['test.html', 'vite.config.ts', 'package-lock.json'];
  return [...inFolders, ...besides].map((path) => readFileSync(resolve(import.meta.dirname, path)));
}

/** The day and the number of the commit that is built, so that a report says what to look at. */
function commit(): string {
  try {
    return execFileSync('git', ['log', '-1', '--format=%cs %h'], { encoding: 'utf8' }).trim();
  } catch {
    return 'of unknown origin';
  }
}

/** Stops the build of a release that uses any code of the all-games test. */
const withoutTest = (): Plugin => ({
  name: 'every-board-without-test',
  load(id) {
    if (!TESTING && id.startsWith(resolve(import.meta.dirname, 'src/testing'))) {
      this.error(`A release may not use ${id}`);
    }
  },
});

/**
 * Puts the games into a folder named after their contents, adds the content security policy and
 * writes the service worker with the list of everything in this release.
 */
function release(files: Map<string, Buffer>, folder: string): Plugin {
  let build = false;
  return {
    name: 'every-board-release',
    configResolved: (config) => {
      build = config.command === 'build';
    },
    configureServer(server) {
      server.middlewares.use((request, response, next) => {
        const file = files.get((request.url ?? '').split(`/${folder}`)[1] ?? '');
        if (!file) return next();
        response.setHeader('content-type', 'application/json');
        response.end(file);
      });
    },
    transformIndexHtml: (_, { filename }) => {
      // The test frames itself to get the size of a phone.
      const policy = filename.endsWith('test.html') ? `${POLICY}; frame-src 'self'` : POLICY;
      return build
        ? [
            {
              tag: 'meta',
              attrs: { 'http-equiv': 'Content-Security-Policy', content: policy },
              injectTo: 'head-prepend',
            },
          ]
        : [];
    },
    generateBundle: {
      order: 'post',
      handler(_, bundle) {
        const games = [...files].map(([name, source]) => [`${folder}${name}`, source] as const);
        const made = Object.values(bundle).map(
          (item) => [item.fileName, item.type === 'chunk' ? item.code : item.source] as const,
        );
        const fixed = ['icon.svg', 'app.webmanifest'].map(
          (name) => [name, readFileSync(resolve(import.meta.dirname, 'public', name))] as const,
        );
        const licences = readFileSync(resolve(import.meta.dirname, '../THIRD-PARTY.md'));
        const notices = [['third-party.txt', licences] as const];
        const all = [...made, ...fixed, ...notices, ...games].sort(([a], [b]) =>
          a.localeCompare(b),
        );
        for (const [fileName, source] of [...games, ...notices]) {
          this.emitFile({ type: 'asset', fileName, source });
        }
        // A test build always shows what was last built, so it keeps nothing for later.
        if (TESTING) return;
        const names = all.map(([name]) => name);
        const parts = all.flat();
        const list = ['./', ...names.filter((name) => name !== 'index.html').map((n) => `./${n}`)];
        const template = readFileSync(resolve(import.meta.dirname, 'src/sw.js'), 'utf8');
        const source = template
          .replace('__VERSION__', digest([template, ...parts]))
          .replace('__FILES__', JSON.stringify(list));
        this.emitFile({ type: 'asset', fileName: 'sw.js', source });
      },
    },
  };
}

export default defineConfig(() => {
  const files = data();
  const folder = `data-${digest([...files.values()])}/`;
  return {
    base: './',
    plugins: [withoutTest(), release(files, folder)],
    define: {
      __DATA__: JSON.stringify(folder),
      __RELEASE__: JSON.stringify(commit()),
      __BUILD__: JSON.stringify(TESTING ? digest([...sources(), ...files.values()]) : ''),
    },
    worker: { format: 'es' as const, plugins: () => [withoutTest()] },
    build: {
      target: 'es2023',
      assetsInlineLimit: 0,
      modulePreload: { polyfill: false },
      outDir: TESTING ? 'dist-test' : 'dist',
      rolldownOptions: {
        input: ['index.html', ...(TESTING ? ['test.html'] : [])].map((page) =>
          resolve(import.meta.dirname, page),
        ),
      },
    },
  };
});
