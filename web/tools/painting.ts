/**
 * Paints scenes and pictures of the engine in a browser, with the site's own components and styles,
 * and has the engine's own tool compare them with what it meant (docs/TESTING.md).
 */
import { spawnSync } from 'node:child_process';
import { mkdirSync, readFileSync, rmSync } from 'node:fs';
import { join, resolve } from 'node:path';

import type { Browser, Page } from '@playwright/test';
import { build } from 'vite';

import type { Art, Frame } from '../src/testing/paint.tsx';

const ROOT = resolve(import.meta.dirname, '../..');
const TOOL = join(ROOT, 'target/release/ludii');
export const APPS = join(ROOT, 'target/apps');

/** What can be broken on purpose, to see that it is noticed. */
export const FAULTS = {
  /** Lines end where their last point is. */
  ends: '* { stroke-linecap: butt !important; }',
  /** A role has the colour of another one. */
  roles: ':root { --role-target: #d98e04 !important; }',
  /** Text is a little lower. */
  text: 'svg text { translate: 0 12px; }',
  /** Bold letters are thin. */
  weight: 'svg text { font-weight: 400 !important; }',
  /** Letters have no line around them. */
  rims: 'svg text { stroke: none !important; }',
} as const;
export type Fault = keyof typeof FAULTS;

interface Case extends Frame {
  file: string;
  name: string;
  dark: boolean;
}

/** The site's painter as one script and one style sheet. */
async function painter(): Promise<{ script: string; styles: string }> {
  const made = await build({
    configFile: false,
    logLevel: 'warn',
    root: join(ROOT, 'web'),
    build: {
      write: false,
      target: 'es2023',
      copyPublicDir: false,
      lib: {
        entry: 'src/testing/paint.tsx',
        formats: ['iife'],
        name: 'Painter',
        fileName: 'paint',
        cssFileName: 'paint',
      },
    },
  });
  const files = [made].flat().flatMap((each) => ('output' in each ? each.output : []));
  const script = files.find((file) => file.type === 'chunk')?.code;
  const styles = files.find((file) => file.fileName.endsWith('.css'));
  if (!script || styles?.type !== 'asset') throw new Error('The painter could not be built');
  return { script, styles: String(styles.source) };
}

/** Paints every case of a folder into another one, with `jobs` pages at a time. */
export async function paint(
  browser: Browser,
  { folder, into, jobs = 2, fault }: { folder: string; into: string; jobs?: number; fault?: Fault },
): Promise<number> {
  const { cases } = JSON.parse(readFileSync(join(folder, 'index.json'), 'utf8')) as {
    cases: Case[];
  };
  const { script, styles } = await painter();
  rmSync(into, { recursive: true, force: true });
  mkdirSync(into, { recursive: true });
  const waiting = cases[Symbol.iterator]();
  const work = async () => {
    const context = await browser.newContext({ deviceScaleFactor: 1 });
    try {
      const page = await context.newPage();
      await page.setContent('<!doctype html><html lang="en"><body></body></html>');
      await page.addStyleTag({ content: styles });
      if (fault) await page.addStyleTag({ content: FAULTS[fault] });
      await page.addScriptTag({ content: script });
      for (const each of waiting) await one(page, each, folder, into);
    } finally {
      await context.close();
    }
  };
  await Promise.all(Array.from({ length: jobs }, work));
  return cases.length;
}

async function one(page: Page, each: Case, folder: string, into: string): Promise<void> {
  const { file, dark, width, height, places } = each;
  const art = JSON.parse(readFileSync(join(folder, `${file}.json`), 'utf8')) as Art;
  await page.emulateMedia({ colorScheme: dark ? 'dark' : 'light' });
  await page.setViewportSize({ width, height });
  await page.evaluate(([art, frame]) => window.paint(art, frame), [
    art,
    { width, height, places },
  ] as const);
  await page.screenshot({ path: join(into, `${file}.png`) });
}

/** Compares what was painted with the engine's images. Says what the tool said. */
export function judge(folder: string, painted: string): { passed: boolean; said: string } {
  const { status, stdout, stderr } = spawnSync(TOOL, ['paint', 'check', folder, painted], {
    encoding: 'utf8',
    cwd: ROOT,
  });
  if (status !== 0 && status !== 1) throw new Error(stderr || `${TOOL} could not be run`);
  return { passed: status === 0, said: stdout };
}
