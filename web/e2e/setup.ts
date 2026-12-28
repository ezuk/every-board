/** Builds the engine that a test can tell to fail. */
import { execFileSync } from 'node:child_process';

export default function setup() {
  execFileSync('tools/build.sh', ['web-testing'], {
    cwd: new URL('../../', import.meta.url),
    env: { ...process.env, PROFILE: 'release' },
    stdio: 'inherit',
  });
}
