/** What opens over the table: the menu, the moves so far, the rules and the players. */
import { useEffect, useState } from 'preact/hooks';

import { download, fileName } from '../app/files.ts';
import { back, navigate } from '../app/navigation.ts';
import { engine } from '../app/services.ts';
import type { Table as Game } from '../app/table.ts';
import type { About, Panel, Scene, Turn, View } from '../engine/protocol.ts';
import { PanelArt } from '../paint/Panel.tsx';
import { extent } from '../paint/coords.ts';
import { SeatMenus, Sheet, Story, Swatch } from './common.tsx';

export const saveFile = (game: Game) =>
  download(fileName(game.stored.name), JSON.stringify(game.stored.save, null, 1));

export function More({
  game,
  close,
  ask,
}: {
  game: Game;
  close: () => void;
  ask: (about: 'restart' | 'delete' | 'report') => void;
}) {
  const { key } = game.stored;
  const open = (over: 'moves' | 'players') => () => {
    close();
    navigate({ screen: 'table', key, over });
  };
  const save = () => {
    close();
    saveFile(game);
  };
  const seats = game.state.value.view?.players.map(({ seat }) => seat) ?? [];
  const against = seats.includes('human') && seats.includes('computer');
  return (
    <Sheet title="More" close={close}>
      <div class="list">
        <button type="button" onClick={open('moves')}>
          Moves so far
        </button>
        {game.state.value.view?.players.length !== 0 && (
          <button type="button" onClick={open('players')}>
            Players
          </button>
        )}
        <button type="button" onClick={() => ask('restart')}>
          Restart
        </button>
        <button type="button" onClick={save}>
          Save as a file
        </button>
        <button type="button" onClick={() => ask('report')}>
          Report a problem
        </button>
        <button type="button" class="danger-text" onClick={() => ask('delete')}>
          Delete
        </button>
      </div>
      {against && <p class="quiet">Undo takes back your last move and the answer to it.</p>}
    </Sheet>
  );
}

export function Moves({ game, view }: { game: Game; view: View }) {
  const [turns, setTurns] = useState<Turn[] | null>(null);
  const [shown, setShown] = useState<{ after: number; scene: Scene } | null>(null);
  useEffect(() => {
    game.history().then(setTurns, () => setTurns([]));
  }, [game, view.revision]);
  const show = async (after: number) => {
    const scene = await game.recall(after).catch(() => null);
    if (scene) setShown({ after, scene });
  };
  if (shown) return <Earlier {...shown} list={() => setShown(null)} />;
  const none = view.decisions
    ? 'The moves of this game are shown when it is over.'
    : 'No moves have been made.';
  return (
    <Sheet title="Moves so far" close={() => back()}>
      {turns && !turns.length && <p>{none}</p>}
      <ol class="list">
        {turns?.map((turn, number) => {
          const player = view.players.find((each) => each.number === turn.player);
          return (
            <li key={number}>
              <button type="button" onClick={() => void show(number + 1)}>
                <span class="quiet count">{number + 1}</span>
                <Swatch player={player} night={view.scene.night} />
                <span class="what">
                  <span class="quiet">{player?.name ?? 'Everyone'}</span> {turn.label}
                </span>
              </button>
            </li>
          );
        })}
      </ol>
    </Sheet>
  );
}

/** The position after a number of moves, with whatever lies beside the board. */
function Earlier({ after, scene, list }: { after: number; scene: Scene; list: () => void }) {
  const art = (panel: number) => {
    const shown = scene.panels[panel];
    return (
      shown && (
        <PanelArt
          panel={shown}
          drawings={scene.drawings}
          night={scene.night}
          window={extent(shown)}
          hints={false}
          number={panel}
          clip
        />
      )
    );
  };
  const ratio = (panel: number) => {
    const { width, height } = extent(scene.panels[panel] as Panel);
    return `${width} / ${height}`;
  };
  const beside = scene.panels.flatMap((panel, number) =>
    number > 0 && panel.pieces.length ? [{ label: panel.label, number }] : [],
  );
  return (
    <Sheet title={`After move ${after}`} close={list} plain>
      <div class="earlier panel">{art(0)}</div>
      {beside.length > 0 && (
        <div class="earlier-hands">
          {beside.map(({ label, number }) => (
            <figure key={number}>
              <div class="panel" style={{ aspectRatio: ratio(number) }}>
                {art(number)}
              </div>
              <figcaption class="quiet">{label}</figcaption>
            </figure>
          ))}
        </div>
      )}
      <button type="button" class="main" onClick={() => back()}>
        Back to the game
      </button>
    </Sheet>
  );
}

export function Rules({ game }: { game: Game }) {
  const [about, setAbout] = useState<About | 'unknown' | null>(null);
  useEffect(() => {
    const { game: origin, options, ruleset } = game.stored.save;
    engine.send('page', { game: origin, options, ruleset }).then(
      (page) => setAbout(page.about),
      () => setAbout('unknown'),
    );
  }, [game]);
  return (
    <Sheet title="Rules" close={() => back()}>
      {about === null && <p class="quiet">Reading the rules…</p>}
      {about === 'unknown' && <p>The rules could not be read.</p>}
      {about && about !== 'unknown' && (
        <>
          <Story about={about} />
          {!about.rules && <p>The author wrote no rules in words.</p>}
        </>
      )}
    </Sheet>
  );
}

export function Seats({ game, view }: { game: Game; view: View }) {
  return (
    <Sheet title="Players" close={() => back()}>
      {view.computerRefusal ? (
        <p>{view.computerRefusal}</p>
      ) : (
        <SeatMenus
          view={view}
          seats={view.players.map(({ seat }) => seat)}
          choose={(seats) => void game.seats(seats)}
        />
      )}
    </Sheet>
  );
}
