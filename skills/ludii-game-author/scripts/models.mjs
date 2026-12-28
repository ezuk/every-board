#!/usr/bin/env node
// Finds and shows finished games of Ludii, as models for new ones. Run it without arguments for help.

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliDecompressSync } from 'node:zlib';

const HELP = `Finds and shows the 1,296 finished games of Ludii.

  node models.mjs find <words> ...    games that have these in their rules or description
      "move Hop"                      a rule of the language, with its first word
      '"HopCapture"'                  a ready-made definition, a piece or another name in quotes
      "must capture"                  words of the description
      --in board/war                  only this family
      --players 3                     only games that three can play
      --most 40                       how many to list. Usually 15
  node models.mjs show <name>         the rules of a game, in words and as a file
      --all                           with all options, sources and looks
  node models.mjs families            the families and how many games they have
`;

const PACK = new URL('games.json.br', import.meta.url);
const FOLDER = fileURLToPath(new URL('../../../games/lud/', import.meta.url));

/** Every game: its path without the ending, and its text. */
function games() {
  if (existsSync(PACK)) {
    const packed = JSON.parse(brotliDecompressSync(readFileSync(PACK)).toString('utf8'));
    return Object.entries(packed);
  }
  const files = readdirSync(FOLDER, { recursive: true }).filter((name) => name.endsWith('.lud'));
  const path = (name) => relative('.', name).split(sep).join('/').slice(0, -'.lud'.length);
  return files.sort().map((name) => [path(name), readFileSync(join(FOLDER, name), 'utf8')]);
}

/** The end of the bracket that opens at a place. Quoted texts and comments are passed over. */
function closing(text, start) {
  let depth = 0;
  for (let at = start; at < text.length; at++) {
    const letter = text[at];
    if (letter === '"') {
      do at = text.indexOf('"', at + 1);
      while (at > 0 && text[at - 1] === '\\');
      if (at < 0) break;
    } else if (letter === '/' && text[at + 1] === '/') {
      at = text.indexOf('\n', at);
      if (at < 0) break;
    } else if (letter === '(') {
      depth++;
    } else if (letter === ')' && --depth === 0) {
      return at + 1;
    }
  }
  return text.length;
}

/** The rules of a file, and what it says about itself. */
function parts(text) {
  const start = text.search(/^\(metadata\b/m);
  if (start < 0) return { rules: text, about: '' };
  const end = closing(text, start);
  return { rules: text.slice(0, start) + text.slice(end), about: text.slice(start, end) };
}

/** The texts of one kind in the metadata, such as the description. */
function told(about, kind) {
  const texts = about.matchAll(new RegExp(`\\(${kind}\\s+"((?:[^"\\\\]|\\\\.)*)"`, 'g'));
  const plain = (text) => text.replace(/<[^>]*>/g, '').replace(/\\"/g, '"').replace(/\s+/g, ' ');
  return [...texts].map((found) => plain(found[1]).trim());
}

const escaped = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** How often a term occurs: as a rule, as a name in quotes, or as words of the description. */
function occurrences(term, rules, about) {
  const count = (pattern, text) => (text.match(pattern) ?? []).length;
  if (term.startsWith('"')) return count(new RegExp(escaped(term), 'g'), rules);
  const words = term.trim().split(/\s+/).map(escaped);
  const asRule = count(new RegExp(`\\(${words.join('\\s+')}(?![A-Za-z])`, 'g'), rules);
  return asRule || count(new RegExp(`\\b${words.join('\\s+')}`, 'gi'), about);
}

/** The numbers of players that a file or one of its options allows. */
function players(rules) {
  const fixed = [...rules.matchAll(/\(players\s+(\d+)/g)].map((found) => Number(found[1]));
  for (const list of rules.matchAll(/\(players\s*\{/g)) {
    const text = rules.slice(list.index, closing(rules, list.index));
    fixed.push((text.match(/\(player\b/g) ?? []).length);
  }
  if (/\(players\s+<|"NumPlayers"/.test(rules)) {
    const option = rules.match(/\(option\s+"Players"[^]*?\n\)/)?.[0] ?? '';
    fixed.push(...[...option.matchAll(/<(\d+)>/g)].map((found) => Number(found[1])));
  }
  if (rules.includes('"TwoPlayersNorthSouth"')) fixed.push(2);
  return [...new Set(fixed)].sort((a, b) => a - b);
}

const lines = (text) => text.split('\n').filter((line) => line.trim()).length;

function find(terms, { family = '', count, most = 15 }) {
  const found = [];
  for (const [path, text] of games()) {
    if (!path.startsWith(family)) continue;
    const { rules, about } = parts(text);
    if (count && !players(rules).includes(count)) continue;
    const described = `${path} ${[...told(about, 'description'), ...told(about, 'rules')].join(' ')}`;
    const hits = terms.filter((term) => occurrences(term, rules, described) > 0);
    if (hits.length) found.push({ path, rules, about, hits, size: lines(rules) });
  }
  if (!found.length) return `No game has ${terms.join(' or ')}.\n`;
  // A term that few games have says more than one that many have.
  const having = (term) => found.filter((game) => game.hits.includes(term)).length;
  const weights = new Map(terms.map((term) => [term, Math.log(1 + found.length / Math.max(1, having(term)))]));
  const weight = (game) => game.hits.reduce((sum, term) => sum + weights.get(term), 0);
  found.sort((a, b) => weight(b) - weight(a) || a.size - b.size);
  const whole = found.filter((game) => game.hits.length === terms.length).length;
  const order = whole || terms.length === 1 ? 'The shortest come first.' : 'Those with the rarest words come first.';
  const out = [`${whole} games have all of it, ${found.length} some of it. ${order}`, ''];
  if (!whole) {
    const counts = terms.map((term) => `${term} ${having(term)}`);
    out.splice(1, 0, `Games for each: ${counts.join(', ')}. Try other words for the same thing, or fewer.`);
  }
  for (const { path, rules, about, hits, size } of found.slice(0, most)) {
    const [name, folder] = [path.split('/').pop(), path.split('/').slice(0, -1).join('/')];
    const about1 = told(about, 'description')[0] ?? '';
    const short = about1.length > 160 ? `${about1.slice(0, 157)}...` : about1;
    const number = players(rules).join(', ') || '?';
    const missing = hits.length < terms.length ? `. Only ${hits.join(', ')}` : '';
    out.push(`${name} (${folder}, ${size} lines, players ${number}${missing})`, `    ${short}`);
  }
  return `${out.join('\n')}\n`;
}

function show(name, all) {
  const wanted = name.toLowerCase().replace(/\.lud$/, '');
  const known = games();
  const ends = (test) => known.filter(([path]) => test(path.toLowerCase()));
  let found = ends((path) => path === wanted || path.endsWith(`/${wanted}`));
  if (!found.length) {
    found = ends((path) => path.split('/').pop().includes(wanted));
    if (found.length !== 1) {
      const names = found.slice(0, 30).map(([path]) => path.split('/').pop());
      const near = names.length ? ` Do you mean: ${names.join(', ')}?` : '';
      return { text: `No finished game is called ${name}.${near}\n`, code: 1 };
    }
  }
  const [path, text] = found[0];
  if (all) return { text: `// ${path}.lud, from Ludii 1.3.14\n\n${text}`, code: 0 };
  const { rules, about } = parts(text);
  const say = (kind) => told(about, kind).map((line) => `// ${kind}: ${line}`);
  const head = [`// ${path}.lud, from Ludii 1.3.14`, ...say('description'), ...say('rules')];
  return { text: `${head.join('\n')}\n\n${rules.trim()}\n`, code: 0 };
}

function families() {
  const counts = new Map();
  for (const [path] of games()) {
    const family = path.split('/').slice(0, -1).join('/');
    counts.set(family, (counts.get(family) ?? 0) + 1);
  }
  return `${[...counts].map(([family, count]) => `${family}: ${count}`).join('\n')}\n`;
}

/** The command and its words, and the values of the options. */
function read(args) {
  const [options, words] = [{}, []];
  for (let at = 0; at < args.length; at++) {
    if (args[at] === '--all') options.all = true;
    else if (args[at] === '--in') options.family = args[++at];
    else if (args[at] === '--players') options.count = Number(args[++at]);
    else if (args[at] === '--most') options.most = Number(args[++at]);
    else words.push(args[at]);
  }
  return { options, command: words[0], words: words.slice(1) };
}

process.stdout.on('error', () => process.exit());
const { options, command, words } = read(process.argv.slice(2));
if (command === 'find' && words.length) {
  process.stdout.write(find(words, options));
} else if (command === 'show' && words.length) {
  const { text, code } = show(words.join(' '), options.all);
  process.stdout.write(text);
  process.exitCode = code;
} else if (command === 'families') {
  process.stdout.write(families());
} else {
  process.stdout.write(HELP);
}
