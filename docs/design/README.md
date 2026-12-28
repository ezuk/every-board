# Drafts of the look

The owner picked these two out of four on 26 December 2026. They show what the apps aim at: Studio by day, Lamplight by night. The boards are real ones from the engine with other paint. Everything around them is a drawing, not the app. `docs/APPS.md` has the values that the apps use.

| Draft | Idea |
|---|---|
| `studio.mjs` | Every game in a world of its own colour, boards like objects in a photo studio |
| `lamplight.mjs` | Dark, with wood, ivory and one lamp above the board |

To draw them again: `npm install` here, `npm run build` in `web/`, `node web/tools/serve.ts 5200`, `node docs/design/dump.mjs` for the boards, then `DPR=2 node docs/design/studio.mjs`. The pictures go to `docs/design/out`. `CHROME` names an installed Chrome.

`sheet.mjs` is not a draft. It lays the library pictures of many games at an angle, by day and by night, to see whether the colours suit all kinds of boards: `node docs/design/sheet.mjs <out.png> <first number, or names with commas> <step> <how many>`, after `tools/build.sh pack`.
