import { render } from 'preact';

import { follow } from './app/navigation.ts';
import { loadLibrary, loadStored } from './app/services.ts';
import { loadSettings } from './app/settings.ts';
import { App } from './screens/App.tsx';
import { Unable } from './screens/common.tsx';
import './styles.css';

loadSettings();
follow();
void loadLibrary();
void loadStored();

/** Whether the browser has what the engine runs on. */
const able = typeof WebAssembly === 'object' && typeof Worker === 'function';

const root = document.getElementById('app');
if (root) render(able ? <App /> : <Unable />, root);

if (import.meta.env.PROD && 'serviceWorker' in navigator) {
  navigator.serviceWorker.register('./sw.js').catch(() => {});
}
