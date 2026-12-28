/** The Worker that holds the engine. It loads the WASM and the pack, then answers one at a time. */
import init, { Engine } from '../../engine/ludii.js';
import type { FromWorker, ToWorker } from './client.ts';

const post = (message: FromWorker) => self.postMessage(message);
let engine: Engine | undefined;

async function start(pack: string) {
  // The measures and the size of the engine's memory are read by `tools/measure.ts`.
  const began = performance.now();
  const [wasm, bytes] = await Promise.all([
    init().then((wasm) => {
      performance.measure('engine', { start: began });
      return wasm;
    }),
    fetch(pack).then((response) => {
      if (!response.ok) throw new Error(`The games could not be loaded (${response.status})`);
      return response.arrayBuffer();
    }),
  ]);
  const loaded = performance.now();
  engine = new Engine(new Uint8Array(bytes));
  performance.measure('games', { start: loaded });
  Object.assign(self, { memoryBytes: () => wasm.memory.buffer.byteLength });
  post({ is: 'ready' });
}

self.onmessage = ({ data }: MessageEvent<ToWorker>) => {
  if (data.is === 'start') {
    start(data.pack).catch((error: unknown) => post({ is: 'failed', message: String(error) }));
    return;
  }
  try {
    if (!engine) throw new Error('The engine has not started');
    post({ is: 'answer', text: engine.answer(data.text) });
  } catch (error) {
    // A trap leaves the engine unusable, so the page starts a new Worker.
    post({ is: 'failed', message: String(error) });
  }
};
