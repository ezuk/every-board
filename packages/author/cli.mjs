#!/usr/bin/env node
// The checker for authors of games on the command line. "help" lists its commands.

import { readFileSync, writeFileSync } from 'node:fs';

import { needs, run } from './index.mjs';

function main(args) {
  const files = {};
  try {
    for (const name of needs(args)) {
      files[name] = readFileSync(name, 'utf8');
    }
    const { code, text, file } = run(args, files);
    if (file) {
      writeFileSync(file.name, file.content);
    }
    (code >= 2 ? process.stderr : process.stdout).write(text);
    return code;
  } catch (error) {
    process.stderr.write(`${error.message}\n`);
    return 2;
  }
}

// Whoever reads the answer may stop before its end.
process.stdout.on('error', () => process.exit());
const args = process.argv.slice(2);
process.exitCode = main(args.length ? args : ['help']);
