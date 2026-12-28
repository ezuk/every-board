#!/usr/bin/env node
// Prints what the reference of the Ludii language says about names.
//
//   node find.mjs "is Line" sow       the entries with these names
//   node find.mjs HopCapture          a ready-made definition
//   node find.mjs Orthogonal          a fixed word, and which rules take it
//   node find.mjs option              a part of a file that is in GRAMMAR.md
//   node find.mjs --about "pie rule"  what fits these words of a rulebook, or most of them
//
// Needs Node and the folder `reference` beside this file, and GRAMMAR.md for the parts of a file.
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REFERENCE = join(HERE, "reference");
const GRAMMAR = join(HERE, "GRAMMAR.md");
const TERMS = "terms.md";
/** The sections of GRAMMAR.md that explain a word. */
const SECTIONS = {
  "a whole file": ["file", "comment", "comments"],
  "pieces of text": ["text", "string", "list", "true", "false"],
  names: ["name", "coordinate", "coordinates"],
  ranges: [".."],
  "how arguments find their place": ["argument", "arguments", "label", "form"],
  definitions: ["define", "definition", "~", "#", "#1", "#2", "#3"],
  options: ["option", "item", "tag", "<>"],
  rulesets: ["ruleset", "usefor"],
  "what the messages mean": ["message", "messages", "error", "errors"],
};
/** The names that the signs have in words, as in `(gt 3 2)`. */
const SIGNS = {
  equals: "=", notequal: "!=", gt: ">", ge: ">=", lt: "<", le: "<=",
  mul: "*", div: "/", sub: "-", mod: "%", pow: "^",
};
/** With more words than this, only the names of what was found are printed. */
const MOST_WORDS = 2500;
const MOST_NAMES = 25;
const MOST_TERMS = 5;

/** The parts of a file below its headings: `{ file, title, text }`. */
function parts(folder, file) {
  const found = readFileSync(join(folder, file), "utf8").split(/^## /m).slice(1);
  return found.map((part) => {
    const end = part.indexOf("\n");
    return { file, title: part.slice(0, end), text: part.slice(end + 1).replace(/\nSource: .*\s*$/, "").trim() };
  });
}

/** Every entry of the reference. */
function entries() {
  const files = readdirSync(REFERENCE).filter((name) => name.endsWith(".md") && name !== "INDEX.md" && name !== TERMS);
  return files.sort().flatMap((file) => parts(REFERENCE, file));
}

/** The section of GRAMMAR.md about a word, in a list. */
function section(name) {
  if (!existsSync(GRAMMAR)) return [];
  const wanted = name.trim().toLowerCase();
  return parts(HERE, "GRAMMAR.md").filter(({ title }) => {
    const known = title.toLowerCase();
    return known === wanted || SECTIONS[known]?.includes(wanted);
  });
}

/** A name without quotes, brackets and capitals, so that `(is Line)` finds `is Line`. */
const plain = (name) => name.toLowerCase().replace(/["()]/g, "").replace(/\s+/g, " ").trim();

/** The title without what it is told apart by, as in `if (number)`. */
const bare = (title) => plain(title.replace(/ \(.*\)$|, .*$/, ""));

/** The entries with a name and those that begin with it, or else the one that differs only in spaces. */
function named(all, name) {
  const wanted = SIGNS[plain(name)] ?? plain(name);
  const joined = wanted.replaceAll(" ", "");
  const tests = [
    (entry) => plain(entry.title) === wanted,
    (entry) => bare(entry.title) === wanted,
    (entry) => bare(entry.title).startsWith(`${wanted} `),
    (entry) => bare(entry.title).replaceAll(" ", "") === joined,
  ];
  const [exact, bareName, family, close] = tests.map((test) => all.filter(test));
  if (exact.length) return exact;
  if (bareName.length || family.length) return [...bareName, ...family];
  // The reference tells names apart only where it has to, so "hand (equipment)" may be just "hand".
  const [whole, group] = /^(.+) \([^)]*\)$/.exec(name.trim())?.slice(0, 2) ?? [];
  return close.length || !whole ? close : named(all, group);
}

/** The names that share the most words with one that does not exist, best first. */
function alike(all, name) {
  const wanted = stems(name);
  const shared = (entry) => wanted.filter(has(entry.title)).length;
  const counted = all.map((entry) => [entry, shared(entry)]).filter(([, count]) => count > 1 && count * 2 > wanted.length);
  const most = Math.max(0, ...counted.map(([, count]) => count));
  const near = counted.filter(([, count]) => count === most);
  return near.sort((a, b) => a[0].title.length - b[0].title.length).map(([entry]) => entry);
}

/** The lines about a fixed word in the lists of words. */
function words(all, name) {
  const line = new RegExp(`^- ${plain(name).replace(/[^a-z0-9 ]/g, "\\$&")}: .*$`, "im");
  return all.flatMap((entry) => {
    const found = /^[A-Z]\w+$/.test(entry.title) && line.exec(entry.text);
    const takers = /^Taken by .*$/m.exec(entry.text);
    return found ? [`${found[0]}\n  One of ${entry.title}, in ${entry.file}. ${takers ? takers[0] : ""}`.trimEnd()] : [];
  });
}

/** Joined names with their parts apart, so that a search for "capture" finds HopCapture. */
const apart = (text) => text.replace(/([a-z0-9])(?=[A-Z])/g, "$1 ");

const SMALL_WORDS = new Set("a an and at by for from how i in is it of on or that the to with".split(" "));

/** The words to look for in a question, without their endings: "capturing" as "captur". */
function stems(text) {
  const words = plain(apart(text)).split(/[^a-z0-9]+/).filter(Boolean);
  const telling = words.filter((word) => !SMALL_WORDS.has(word));
  return (telling.length ? telling : words).map((word) => (word.length > 4 ? word.replace(/(ing|ed|es|e|s)$/, "") : word));
}

/** A test whether a text has a word, or one that begins with it. */
function has(text) {
  const words = new Set(plain(`${text} ${apart(text)}`).split(/[^a-z0-9]+/));
  return (word) => words.has(word) || (word.length > 2 && [...words].some((other) => other.startsWith(word)));
}

/** The items that have the most of the words, if it is at least half of them. */
function fullest(items, wanted, textOf) {
  const counted = items.map((item) => [item, wanted.filter(has(textOf(item))).length]);
  const most = counted.reduce((best, [, count]) => Math.max(best, count), 0);
  return most && most * 2 >= wanted.length ? counted.filter(([, count]) => count === most).map(([item]) => item) : [];
}

/** The entries whose title or text has the most of the words, best first. */
function about(all, text) {
  const wanted = stems(text);
  const score = (entry) => {
    const inTitle = has(entry.title);
    const early = has(entry.text.split("\n").slice(2, 6).join(" "));
    return wanted.reduce((sum, word) => sum + (inTitle(word) ? 4 : 0) + (early(word) ? 2 : 0), 0);
  };
  const found = fullest(all, wanted, (entry) => `${entry.title}\n${entry.text}`);
  return found.map((entry) => [entry, score(entry)]).sort((a, b) => b[1] - a[1]).map(([entry]) => entry);
}

/** The lines of the words of rulebooks that fit a question. */
function terms(text) {
  const lines = readFileSync(join(REFERENCE, TERMS), "utf8").split("\n").filter((line) => line.startsWith("- "));
  return fullest(lines, stems(text), (line) => line.slice(0, line.indexOf(": "))).slice(0, MOST_TERMS);
}

/** What fits a question: words of rulebooks, then entries. */
function suggestions(all, text, most) {
  const inRulebooks = terms(text);
  const found = about(all, text);
  const blocks = [];
  if (inRulebooks.length) blocks.push(`In the words of rulebooks:\n${inRulebooks.join("\n")}`);
  if (found.length) blocks.push(`These entries mention it:\n${list(found, most)}`);
  return blocks.join("\n\n");
}

/** One line about an entry: its first sentence. */
function brief({ file, title, text }) {
  const first = text.split("\n").find((line) => line && !line.startsWith("Gives: ")) ?? "";
  return `- ${title}: ${first.split(/(?<=\.) /)[0]} (${file})`;
}

function list(found, most = MOST_NAMES) {
  const more = found.length > most ? [`... and ${found.length - most} more`] : [];
  return [...found.slice(0, most).map(brief), ...more].join("\n");
}

/** What to print about a name, or nothing. */
function answer(all, name) {
  const found = [...named(all, name), ...section(name)];
  const size = found.reduce((sum, entry) => sum + entry.text.split(/\s+/).length, 0);
  if (found.length > 1 && size > MOST_WORDS) {
    return `"${name}" is the name of ${found.length} entries. Ask for one of them:\n${list(found)}`;
  }
  const parts = found.map(({ file, title, text }) => `## ${title}\n(${file})\n\n${text}`);
  const fixed = words(all, name);
  if (fixed.length) parts.push(fixed.join("\n"));
  return parts.join("\n\n");
}

function main(args) {
  if (!args.length || args[0] === "--help") {
    console.log('Usage: node find.mjs <name>... | --about "<words>"');
    return args.length ? 0 : 2;
  }
  const all = entries();
  if (args[0] === "--about") {
    const found = suggestions(all, args.slice(1).join(" "));
    console.log(found || "Nothing found.");
    return found ? 0 : 1;
  }
  let missing = 0;
  const texts = args.map((name) => {
    const text = answer(all, name);
    if (text) return text;
    missing += 1;
    const near = alike(all, name);
    const names = near.length ? `Names like it:\n${list(near, 10)}\n\n` : "";
    return `Nothing is called "${name}". ${names}${suggestions(all, name, 10)}`.trimEnd();
  });
  console.log(texts.join("\n\n"));
  return missing ? 1 : 0;
}

process.exitCode = main(process.argv.slice(2));
