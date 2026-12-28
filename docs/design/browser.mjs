/** A browser on the website, and ways to play there. */
import { createRequire } from 'node:module';
const pw = createRequire(`${import.meta.dirname}/../../web/package.json`)('@playwright/test');
export async function open(options) {
  const executablePath = process.env.CHROME;
  const browser = await pw.chromium.launch(executablePath ? { executablePath } : {});
  const context = await browser.newContext(options);
  return { browser, context, page: await context.newPage() };
}
export const path = (id) => `#/game/${id.split('/').map(encodeURIComponent).join('/')}`;
export async function settled(page) {
  await page.waitForFunction(() => { const t = document.querySelector('.table'); return !t || !t.hasAttribute('data-busy'); }, null, { timeout: 60000 });
}
export function rng(seed) { let s = seed; return (n) => { s = (s * 48271) % 2147483647; return s % n; }; }
export async function step(page, pick) {
  const pass = page.locator('.pass button.main');
  if (await pass.isVisible()) await pass.click();
  if (await page.getByRole('button', { name: 'Play again' }).isVisible()) return false;
  const rev = () => page.locator('.table').evaluateAll(([t]) => Number(t?.dataset.revision));
  const before = await rev();
  const choice = page.locator('.choices ul button');
  const n = await choice.count();
  if (n) await choice.nth(pick(n)).click();
  else {
    const open = page.locator('[role=option][data-use=open]');
    const m = await open.count();
    if (!m) return false;
    await open.nth(pick(m)).dispatchEvent('click');
  }
  await page.waitForFunction((b) => { const t = document.querySelector('.table'); return !t || Number(t.dataset.revision) > b && !t.hasAttribute('data-busy'); }, before, { timeout: 60000 });
  return true;
}
