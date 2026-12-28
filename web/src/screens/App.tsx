/** Shows the screen that the address stands for. */
import { useEffect, useRef, useState } from 'preact/hooks';

import { read } from '../app/files.ts';
import { route } from '../app/navigation.ts';
import { engine, loadStored, slow, take, takeText } from '../app/services.ts';
import { useStore } from '../app/store.ts';
import { APP_NAME } from '../name.ts';
import { Finishes } from '../paint/Shapes.tsx';
import { GamePage } from './GamePage.tsx';
import { Library } from './Library.tsx';
import { Settings } from './Settings.tsx';
import { TableScreen } from './Table.tsx';

const narrow = matchMedia('(max-width: 899px)');

function useNarrow() {
  const [value, setValue] = useState(narrow.matches);
  useEffect(() => {
    const change = () => setValue(narrow.matches);
    narrow.addEventListener('change', change);
    return () => narrow.removeEventListener('change', change);
  }, []);
  return value;
}

/** Opens files that are dropped on the page, and text that is pasted onto it. */
function useDrop() {
  const [over, setOver] = useState(false);
  useEffect(() => {
    const dragging = (event: DragEvent) => {
      if (!event.dataTransfer?.types.includes('Files')) return;
      event.preventDefault();
      setOver(event.type !== 'dragleave' || event.relatedTarget !== null);
    };
    const drop = (event: DragEvent) => {
      if (!event.dataTransfer?.files.length) return;
      event.preventDefault();
      setOver(false);
      void read([...event.dataTransfer.files]).then(take);
    };
    const paste = (event: ClipboardEvent) => {
      const target = event.target as Element;
      if (target.closest('input, textarea')) return;
      const text = event.clipboardData?.getData('text') ?? '';
      if (/^\s*(\/\/[^\n]*\n\s*)*\((game|match)\b/.test(text)) takeText(text);
    };
    addEventListener('dragover', dragging);
    addEventListener('dragleave', dragging);
    addEventListener('drop', drop);
    addEventListener('paste', paste);
    return () => {
      removeEventListener('dragover', dragging);
      removeEventListener('dragleave', dragging);
      removeEventListener('drop', drop);
      removeEventListener('paste', paste);
    };
  }, []);
  return over;
}

export function App() {
  const at = useStore(route);
  const small = useNarrow();
  const dropping = useDrop();
  const page = at.screen === 'game' || at.screen === 'file';
  const library = at.screen === 'library' || page;
  const scrolled = useRef(0);

  useEffect(() => {
    if (!library) return;
    document.title = APP_NAME;
    void loadStored();
    scrollTo(0, scrolled.current);
    const remember = () => (scrolled.current = scrollY);
    addEventListener('scroll', remember, { passive: true });
    return () => removeEventListener('scroll', remember);
  }, [library]);

  useEffect(() => {
    if (at.screen === 'settings') void loadStored();
    // The engine starts loading once the first screen is up.
    const timer = setTimeout(() => engine.warm(), 200);
    return () => clearTimeout(timer);
  }, [at.screen]);

  return (
    <>
      <Finishes />
      {library && (
        <div class={page ? 'shelf beside' : 'shelf'} inert={page && small}>
          <Library />
        </div>
      )}
      {page && (at.screen === 'game' ? <GamePage id={at.id} /> : <GamePage />)}
      {at.screen === 'table' && <TableScreen key={at.key} id={at.key} over={at.over} />}
      {at.screen === 'settings' && <Settings />}
      {dropping && <div class="drop">Drop game files here</div>}
      <Slow />
    </>
  );
}

/** Offers to stop the engine when it has been working for a while. */
function Slow() {
  const is = useStore(slow);
  const ref = useRef<HTMLDivElement>(null);
  // A popover stays on top of open sheets.
  useEffect(() => ref.current?.[is ? 'showPopover' : 'hidePopover']?.(), [is]);
  return (
    <div class="slow" popover="manual" role="status" ref={ref}>
      <span>This is taking a while.</span>
      <button type="button" onClick={() => engine.stop()}>
        Stop
      </button>
    </div>
  );
}
