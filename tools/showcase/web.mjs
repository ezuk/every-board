/**
 * Takes the website pictures of the showcase again.
 * Usage: node tools/showcase/web.mjs [name of a picture...]
 * Build web/dist first. Games are replayed from tools/showcase/saves; set SHOWCASE_ANEW=1 to play them anew.
 */
import { writeFileSync, readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';

import { GAMES } from './games.mjs';
import './puzzles.mjs';
import { SCREENS } from './screens.mjs';
import * as site from './lib.mjs';

const wanted = process.argv.slice(2);
const all = [...GAMES, ...SCREENS];
const server = await site.serve();
const browser = await site.launch();
const failed = [];
try {
  for (const each of all) {
    if (wanted.length && !wanted.includes(each.file)) continue;
    const began = Date.now();
    try {
      await each.take(browser);
      console.log('ok', each.file, Math.round((Date.now() - began) / 1000));
    } catch (error) {
      failed.push(each.file);
      console.log('FAILED', each.file, error.message.slice(0, 1500));
    } finally {
      for (const context of browser.contexts()) await context.close();
    }
  }
} finally {
  await browser.close();
  server.kill();
}

const manifest = all.flatMap(({ file, game, shows, quality }) => {
  const path = join(site.OUT, `${file}.png`);
  if (!existsSync(path)) return [];
  const header = readFileSync(path).subarray(16, 24);
  const size = { width: header.readUInt32BE(0), height: header.readUInt32BE(4) };
  return [{ file: path, game, shows, ...size, quality }];
});
writeFileSync(join(site.OUT, 'manifest.json'), `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`${manifest.length} pictures, ${failed.length} failed ${failed.join(' ')}`);
