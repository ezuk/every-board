/**
 * Serves the built site under a subpath, compressed as a web server would, to test and measure it.
 * Usage: node tools/serve.ts [port]
 *        node tools/serve.ts [port] --test [folder of the test pack]   serves the test build
 */
import { createServer, type ServerResponse } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, join, normalize, resolve } from 'node:path';
import { gzipSync } from 'node:zlib';

export const SUBPATH = '/every/board/';
export const DIST = join(import.meta.dirname, '../dist');
export const TEST_ROOT = join(import.meta.dirname, '../dist-test');
export const TEST_PACK = join(import.meta.dirname, '../../target/apps/tests');

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.json': 'application/json',
  '.txt': 'text/plain; charset=utf-8',
  '.wasm': 'application/wasm',
  '.svg': 'image/svg+xml',
  '.webmanifest': 'application/manifest+json',
};

const packed = new Map<string, { content: Buffer; compressed: Buffer }>();

/** Compresses a file, unless it is the same as the last time. */
function compress(file: string, content: Buffer): Buffer {
  const before = packed.get(file);
  if (before?.content.equals(content)) return before.compressed;
  const compressed = gzipSync(content);
  packed.set(file, { content, compressed });
  return compressed;
}

/** A slow line: how long each answer is in coming, and how fast it then arrives. */
export interface Line {
  delay: number;
  bytesPerSecond: number;
}

/** Sends the bytes a tenth of a second's worth at a time. */
function trickle(response: ServerResponse, bytes: Buffer, { delay, bytesPerSecond }: Line) {
  const step = Math.ceil(bytesPerSecond / 10);
  const next = (from: number) => {
    if (response.destroyed) return;
    if (from >= bytes.length) return response.end();
    response.write(bytes.subarray(from, from + step));
    setTimeout(next, 100, from + step);
  };
  setTimeout(next, delay, 0);
}

/** The file that a path of the site stands for, or nothing if it leads outside its folder. */
function fileOf(path: string, root: string, tests: string | undefined): string | undefined {
  let name = normalize(decodeURIComponent(path) || 'index.html');
  let folder = root;
  if (tests !== undefined && name.startsWith('tests/')) {
    [folder, name] = [tests, name.slice('tests/'.length)];
  }
  const file = join(folder, name);
  return file.startsWith(`${folder}/`) ? file : undefined;
}

/** `tests` is a folder that is served as `tests/`, for the test build. */
export function serve(
  port: number,
  { root = DIST, tests, line }: { root?: string; tests?: string; line?: Line } = {},
) {
  return createServer((request, response) => {
    const path = new URL(request.url ?? '/', 'http://localhost').pathname;
    if (!path.startsWith(SUBPATH)) {
      response.writeHead(404).end();
      return;
    }
    const file = fileOf(path.slice(SUBPATH.length), resolve(root), tests && resolve(tests));
    if (!file) {
      response.writeHead(404).end();
      return;
    }
    readFile(file).then(
      (content) => {
        const compressed = compress(file, content);
        response.writeHead(200, {
          'content-type': TYPES[extname(file)] ?? 'application/octet-stream',
          'content-encoding': 'gzip',
          'content-length': compressed.length,
          'cache-control': 'no-cache',
        });
        if (line) trickle(response, compressed, line);
        else response.end(compressed);
      },
      () => response.writeHead(404).end(),
    );
  }).listen(port, '127.0.0.1');
}

if (process.argv[1] === import.meta.filename) {
  const port = Number(process.argv[2] ?? 4173);
  const testing = process.argv[3] === '--test';
  serve(port, testing ? { root: TEST_ROOT, tests: process.argv[4] ?? TEST_PACK } : {});
  console.log(`http://127.0.0.1:${port}${SUBPATH}${testing ? 'test.html' : ''}`);
}
