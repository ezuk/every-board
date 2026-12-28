/** What the site paints is what the engine means, for games with every style of board and piece. */
import { join } from 'node:path';

import { expect, test } from '@playwright/test';

import { APPS, FAULTS, judge, paint, type Fault } from '../tools/painting.ts';

const SAMPLE = join(APPS, 'paint');

test('boards, pieces and pictures look as the engine means them', async ({
  browser,
  browserName,
}) => {
  const into = join(APPS, `painted-${browserName}`);
  const count = await paint(browser, { folder: SAMPLE, into });
  const { passed, said } = judge(SAMPLE, into);
  expect(passed, said).toBe(true);
  expect(count).toBeGreaterThan(50);
});

for (const fault of Object.keys(FAULTS) as Fault[]) {
  test(`a fault in how the site paints is noticed: ${fault}`, async ({ browser, browserName }) => {
    test.skip(browserName !== 'chromium', 'the judge is the same for every browser');
    const into = join(APPS, `painted-${browserName}-${fault}`);
    await paint(browser, { folder: SAMPLE, into, fault });
    expect(judge(SAMPLE, into).passed).toBe(false);
  });
}
