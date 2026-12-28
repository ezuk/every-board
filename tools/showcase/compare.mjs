// Checks the packed games in Chromium: pictures against the drawn SVG files, then the controls.
// Run replays.py first. Uses the Playwright in web/node_modules.
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import assert from "node:assert/strict";

const root = fileURLToPath(new URL("../../", import.meta.url));
const out = `${root}target/showcase/replays/`;
const { chromium } = createRequire(`${root}web/package.json`)("playwright");

const browser = await chromium.launch();
try {
  const viewport = { width: 900, height: 1000 };
  const original = await browser.newPage({ viewport });
  const page = await browser.newPage({ viewport });
  const errors = [];
  const requests = [];
  page.on("pageerror", (error) => errors.push(String(error)));
  page.on("console", (message) => message.type() === "error" && errors.push(message.text()));
  page.on("request", (request) => requests.push(request.url()));
  await page.goto(pathToFileURL(`${out}example.html`).href);

  const players = page.locator(".player");
  const names = ["gyan-chaupar", "reversi", "trax", "oware", "bashni", "hex", "baghchal", "plakoto"];
  assert.equal(await players.count(), names.length);
  let compared = 0;
  for (const [index, name] of names.entries()) {
    const game = JSON.parse(readFileSync(`${out}${name}.json`, "utf8"));
    const last = game.frames.length - 1;
    const width = Math.ceil(Math.max(...game.frames.map((frame) => Number(frame[0]))));
    const player = players.nth(index);
    // At the corner of the window and at natural size, so that pixels line up.
    await player.evaluate((host, width) => {
      host.style.cssText = "position:fixed;left:0;top:0;z-index:1;background:#fff";
      host.querySelector("h2").style.display = "none";
      host.querySelector(".board").style.width = `${width}px`;
    }, width);
    for (const turn of [0, 1, 7, ...[0.25, 0.5, 0.75, 1].map((part) => Math.round(last * part))]) {
      await player.locator("input").fill(String(turn));
      const file = `${out}svg/${name}/${String(turn).padStart(3, "0")}.svg`;
      const [w, h] = game.frames[turn].map(Number);
      const clip = { x: 0, y: 0, width: Math.floor(w), height: Math.floor(h) };
      // The drawn file inline in a bare page, which Chromium paints the same way as the player.
      // (A file opened by itself differs by antialiasing at the edges.)
      const svg = readFileSync(file, "utf8");
      await original.setContent(`<!doctype html><body style="margin:0;background:#fff">${svg}`);
      const [a, b] = [await original.screenshot({ clip }), await page.screenshot({ clip })];
      const differing = await page.evaluate(countDiffering, [a, b].map((png) => png.toString("base64")));
      assert.equal(differing, 0, `${name} turn ${turn}: ${differing} pixels differ`);
      // The comparison has to notice another turn.
      if (turn === 7) {
        await player.locator("input").fill("8");
        const other = await page.screenshot({ clip });
        assert.notEqual(
          await page.evaluate(countDiffering, [a, other].map((png) => png.toString("base64"))),
          0,
          `${name}: turns 7 and 8 look alike`,
        );
      }
      compared += 1;
    }

    const slider = player.locator("input");
    const status = player.locator("output");
    const button = player.locator("button");
    await slider.fill("10");
    await slider.press("ArrowRight");
    assert.equal(await slider.inputValue(), "11");
    await player.locator(".board").click();
    await page.keyboard.press("ArrowLeft");
    await page.keyboard.press("ArrowLeft");
    assert.equal(await slider.inputValue(), "9");
    await page.keyboard.press("End");
    assert.match(await status.textContent(), new RegExp(`^Turn ${last} of ${last}\\.`));
    await button.click();
    await page.waitForTimeout(1500);
    assert.ok(Number(await slider.inputValue()) >= 1 && Number(await slider.inputValue()) < 5);
    await button.click();
    const stopped = await slider.inputValue();
    await page.waitForTimeout(800);
    assert.equal(await slider.inputValue(), stopped);
    await player.evaluate((host) => (host.style.display = "none"));
    console.log(`${name}: pictures and controls pass`);
  }
  assert.deepEqual(errors, []);
  assert.equal(requests.length, 1, requests.join(" "));
  console.log(`${compared} pictures equal to the drawn SVG, pixel for pixel`);

  await page.reload();
  await page.setViewportSize({ width: 1200, height: 1000 });
  for (let index = 0; index < names.length; index++) await players.nth(index).locator("input").fill("31");
  await page.screenshot({ path: `${out}example.png`, fullPage: true });
} finally {
  await browser.close();
}

// Runs in the page.
async function countDiffering(pngs) {
  const [a, b] = await Promise.all(
    pngs.map(async (data) => {
      const image = new Image();
      image.src = `data:image/png;base64,${data}`;
      await image.decode();
      const context = new OffscreenCanvas(image.width, image.height).getContext("2d");
      context.drawImage(image, 0, 0);
      return context.getImageData(0, 0, image.width, image.height).data;
    }),
  );
  let differing = a.length === b.length ? 0 : 1;
  for (let at = 0; at < a.length; at += 4) {
    if (a[at] !== b[at] || a[at + 1] !== b[at + 1] || a[at + 2] !== b[at + 2]) differing += 1;
  }
  return differing;
}
