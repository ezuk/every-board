# ludii-engine

The engine of the website, as a package. It plays any Ludii game file from commands in JSON. It
draws nothing and knows the screen only as positions on panels: your code paints the scene it
sends and reports touches.

It is written by `tools/build.sh web` (after `npm ci` in `web/`). Add the folder as a dependency,
or make an archive with `npm pack`.

```js
import { start } from 'ludii-engine';

const ask = await start();
const file = { name: 'Mine.lud', text };
const { session, view } = ask('open', {
  game: { own: { file, definitions: [] } },
  options: [],
  ruleset: null,
  seats: ['human', 'computer'],
  seed, // 64 hexadecimal digits from crypto.getRandomValues
});
console.log(view.status);
ask('touch', { session, panel: 0, x, y });
```

- `ask(op, command)` is typed: the commands and answers are in `types/protocol.d.ts`.
- A refused command throws an `EngineError`, whose `failure` says why.
- A command takes as long as it takes. Call the engine from a Worker, as the website does. After a
  trap the engine cannot be used again: start a new Worker.
- In Node, give `start` the bytes of `engine/ludii_bg.wasm` as `wasm`.
- `examples/web/index.html` in the repository is a whole page that plays a game with it.

The version is that of the engine. `PROTOCOL` changes when a command or answer changes in a way
that older code cannot read. `NOTICE.md` and `THIRD-PARTY.md` say what the files are made of.
