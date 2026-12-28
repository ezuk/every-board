#!/usr/bin/env node
// The checker for game files. "help" lists its commands.

import { existsSync } from 'node:fs';

if (existsSync(new URL('checker/engine/', import.meta.url))) {
  await import('./checker/cli.mjs');
} else {
  process.stderr.write(
    'The checker is not built yet. In the repository of Every Board run: tools/build.sh author\n',
  );
  process.exitCode = 3;
}
