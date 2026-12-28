/** Where a game is played. */
import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';

import { back, navigate } from '../app/navigation.ts';
import type { Over } from '../app/route.ts';
import { complaint, engine, handover, loadStored } from '../app/services.ts';
import { settings, slides } from '../app/settings.ts';
import { storage } from '../app/storage.ts';
import { useStore } from '../app/store.ts';
import { Table as Game, type TableState } from '../app/table.ts';
import { place } from '../app/words.ts';
import type { Failure, Player, Pos, View } from '../engine/protocol.ts';
import { Boards } from './Boards.tsx';
import { Coach } from './Coach.tsx';
import { Confirm, Problem, RoundButton, Swatch } from './common.tsx';
import { Icon } from './Icon.tsx';
import { Report } from './Report.tsx';
import { More, Moves, Rules, saveFile, Seats } from './TableSheets.tsx';

/** The table of a session, made when its screen opens and left when it closes. */
function useTable(key: string) {
  const [game, setGame] = useState<Game | null>(null);
  const [missing, setMissing] = useState(false);
  useEffect(() => {
    let table: Game | undefined;
    let left = false;
    const open = async () => {
      const handed = handover.get(key);
      handover.delete(key);
      const stored = handed?.stored ?? (await storage.get(key).catch(() => undefined));
      if (left) return;
      if (!stored) {
        setMissing(true);
        return;
      }
      // A tutorial is not stored: it starts afresh each time.
      table = new Game(engine, handed?.again ? null : storage, stored, {
        coordinates: settings.value.coordinates,
        again: handed?.again,
      });
      setGame(table);
      await table.start(handed?.opened);
    };
    void open();
    return () => {
      left = true;
      // The last move may only be stored now, and the library shows how many there are.
      void table?.leave().then(loadStored);
    };
  }, [key]);
  return { game, missing };
}

export function TableScreen({ id, over }: { id: string; over?: Over | undefined }) {
  const { game, missing } = useTable(id);
  if (missing) {
    const lesson = id.startsWith('learn-');
    return (
      <main class="notice">
        <h1>{lesson ? 'This tutorial is over' : 'This game is not on this device'}</h1>
        <p>
          {lesson
            ? 'A tutorial is not kept. Open the game and choose Learn to play to see it again.'
            : 'It may have been deleted, or the address comes from another device.'}
        </p>
        <button type="button" class="main" onClick={() => navigate({ screen: 'library' })}>
          Library
        </button>
      </main>
    );
  }
  return game ? <TableView game={game} over={over} /> : <Waiting />;
}

const Waiting = () => (
  <main class="notice">
    <p role="status">Setting up the board…</p>
    <button type="button" onClick={() => back()}>
      Library
    </button>
  </main>
);

/** Takes back with U and does again with R, unless something is open over the table. */
function useUndoKeys(game: Game, covered: boolean) {
  useEffect(() => {
    if (covered) return;
    const keys = (event: KeyboardEvent) => {
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      const pressed = event.key.toLowerCase();
      if (pressed === 'u' && game.state.value.view?.canUndo) void game.undo();
      else if (pressed === 'r' && game.state.value.view?.canRedo) void game.redo();
    };
    addEventListener('keydown', keys);
    return () => removeEventListener('keydown', keys);
  }, [game, covered]);
}

/**
 * Keeps as much room for the choices as they have needed, so that the board stays where it is. A
 * table that is taller than the screen has none to spare.
 */
function useRoom() {
  const holder = useRef<HTMLDivElement>(null);
  const room = useRef({ most: 0, spare: true }).current;
  const set = (height: number) => holder.current?.style.setProperty('--room', `${height}px`);
  useLayoutEffect(() => {
    const choices = holder.current?.firstElementChild;
    if (!room.spare || !(choices instanceof HTMLElement)) return;
    room.most = Math.max(room.most, choices.offsetHeight);
    set(room.most);
    const { scrollHeight, clientHeight } = document.documentElement;
    room.spare = scrollHeight <= clientHeight;
    if (!room.spare) set(0);
  });
  useEffect(() => {
    const forget = () => {
      Object.assign(room, { most: 0, spare: true });
      set(0);
    };
    addEventListener('resize', forget);
    return () => removeEventListener('resize', forget);
  }, []);
  return holder;
}

/** The table of a game that is being played. */
export function TableView({ game, over }: { game: Game; over?: Over | undefined }) {
  const state = useStore(game.state);
  const { hints } = useStore(settings);
  const [zoomed, setZoomed] = useState(false);
  const [wholeBoard, setWholeBoard] = useState(0);
  const [asking, setAsking] = useState<'more' | 'restart' | 'delete' | 'report' | null>(null);
  const { view, busy, thinking, problem } = state;
  const { name, key } = game.stored;

  useEffect(() => {
    document.title = name;
  }, [name]);
  useUndoKeys(game, !!over || !!asking);
  const room = useRoom();

  const close = () => setAsking(null);
  const restart = () => {
    close();
    void game.restart();
  };
  const remove = () => {
    close();
    game.delete();
    void storage
      .remove(key)
      .catch(() => complaint.set(`${name} could not be deleted.`))
      .then(() => navigate({ screen: 'library' }, true));
  };
  /** Asks first if there are moves to lose. */
  const ask = (about: 'restart' | 'delete' | 'report') => {
    if (view?.decisions || about === 'report') setAsking(about);
    else if (about === 'restart') restart();
    else remove();
  };
  const deleting = asking === 'delete' && (
    <Confirm
      title="Delete this game?"
      detail="It cannot be brought back."
      action="Delete"
      danger
      act={remove}
      close={close}
    />
  );
  const reporting = asking === 'report' && <Report subject={() => game.subject()} close={close} />;
  if (problem) {
    return (
      <Unplayable game={game} problem={problem} ask={setAsking}>
        {deleting}
        {reporting}
      </Unplayable>
    );
  }
  if (!view) return <Waiting />;
  // While the device is passed on, nothing of the position is painted.
  if (view.passTo !== null) return <Pass view={view} busy={busy} ready={() => void game.look()} />;

  const waiting = busy || view.computer || view.over;
  const { lesson } = view;
  const [board, ...beside] = view.scene.panels;
  const hands = beside.length;
  const play = {
    touch: (panel: number, at: Pos, reach: number) => void game.touch(panel, at, reach),
    pick: (panel: number, spot: number) => void game.pick(panel, spot),
  };
  return (
    <main
      class={`table${hands ? '' : ' only'}${lesson ? ' learning' : ''}`}
      style={{ '--hands': Math.max(1, hands), '--tall': board ? board.height / board.width : 1 }}
      data-world={view.scene.world}
      data-decisions={view.decisions}
      data-revision={view.revision}
      data-busy={busy || thinking ? '' : undefined}
    >
      <header class="head">
        <RoundButton sign="back" name="Back to the library" act={() => back()} />
        <h1>{name}</h1>
        {zoomed && (
          <button type="button" class="soft" onClick={() => setWholeBoard(wholeBoard + 1)}>
            Whole board
          </button>
        )}
        <RoundButton
          sign="rules"
          name="Rules"
          act={() => navigate({ screen: 'table', key, over: 'rules' })}
        />
      </header>
      <Players view={view} mine={false} />
      <Boards
        scene={view.scene}
        revision={view.revision}
        hints={hints}
        animate={slides()}
        zoomed={setZoomed}
        wholeBoard={wholeBoard}
        play={waiting ? undefined : play}
      />
      <Players view={view} mine />
      {lesson ? (
        <div class="talk">
          <Coach
            game={game}
            state={state}
            view={view}
            lesson={lesson}
            report={() => setAsking('report')}
          />
        </div>
      ) : (
        <div class="talk">
          <Say state={state} view={view} />
          <div class="choices" ref={room}>
            <Choices game={game} state={state} view={view} />
          </div>
        </div>
      )}
      {!lesson && (
        <nav class="controls" aria-label="Game">
          <button type="button" disabled={!view.canUndo} onClick={() => void game.undo()}>
            <Icon of="undo" />
            Undo
          </button>
          <button type="button" disabled={!view.canRedo} onClick={() => void game.redo()}>
            <Icon of="redo" />
            Redo
          </button>
          <button type="button" aria-haspopup="dialog" onClick={() => setAsking('more')}>
            <Icon of="more" />
            More
          </button>
        </nav>
      )}
      {asking === 'more' && <More game={game} close={close} ask={ask} />}
      {asking === 'restart' && (
        <Confirm
          title="Start this game again?"
          detail="The moves made so far will be lost."
          action="Restart"
          act={restart}
          close={close}
        />
      )}
      {deleting}
      {reporting}
      {over === 'moves' && <Moves game={game} view={view} />}
      {over === 'rules' && <Rules game={game} />}
      {over === 'players' && <Seats game={game} view={view} />}
    </main>
  );
}

/** Shown in place of a game that cannot be set up again. */
function Unplayable({
  game,
  problem,
  ask,
  children,
}: {
  game: Game;
  problem: Failure;
  ask: (about: 'delete' | 'report') => void;
  children: ComponentChildren;
}) {
  const again = problem.kind === 'cancelled' || problem.kind === 'broken';
  return (
    <main class="notice">
      <h1>{game.stored.name}</h1>
      <Problem failure={problem} heading="This game cannot go on">
        <div class="buttons">
          {again && (
            <button type="button" class="main" onClick={() => void game.retry()}>
              Try again
            </button>
          )}
          <button type="button" class={again ? undefined : 'main'} onClick={() => back()}>
            Library
          </button>
          <button type="button" onClick={() => saveFile(game)}>
            Save as a file
          </button>
          <button type="button" onClick={() => ask('report')}>
            Report a problem
          </button>
          <button type="button" class="danger" onClick={() => ask('delete')}>
            Delete
          </button>
        </div>
      </Problem>
      {children}
    </main>
  );
}

function Players({ view, mine }: { view: View; mine: boolean }) {
  const shown = view.players.filter((player) => (player.number === 1) === mine);
  if (!shown.length) return null;
  return (
    <ul
      class={`players ${mine ? 'mine' : 'others'} ${shown.length > 3 ? 'crowd' : ''}`}
      aria-label={mine ? 'Player 1' : 'Other players'}
    >
      {shown.map((player) => (
        <Name key={player.number} player={player} view={view} />
      ))}
    </ul>
  );
}

function Name({ player, view }: { player: Player; view: View }) {
  const active = view.mover === player.number;
  return (
    <li class={active ? 'player active' : 'player'} aria-current={active || undefined}>
      <Swatch player={player} night={view.scene.night} />
      <span class="who">{player.name}</span>
      {player.seat === 'computer' && <span class="quiet">Computer</span>}
      {player.number === view.you && view.players.length > 1 && <span class="quiet">You</span>}
      {player.score !== null && (
        <span class="score">
          {player.score}
          {player.scoreSuffix && <span class="quiet"> {player.scoreSuffix}</span>}
        </span>
      )}
      {player.rank !== null && <span class="quiet">{place(player.rank, view.players)}</span>}
      {!player.playing && player.rank === null && !view.over && <span class="quiet">Out</span>}
    </li>
  );
}

/** Whose turn it is or how the game ended, and what else there is to know. */
function Say({ state, view }: { state: TableState; view: View }) {
  return (
    <div class="say">
      <div role="status">
        <p class="status">{view.status}</p>
        {view.notes.map((note) => (
          <p key={note}>{note}</p>
        ))}
        {state.notice && <p class="quiet">{state.notice}</p>}
        {state.unsaved && (
          <p class="quiet">
            This browser could not store the game. To keep it, choose More, then Save as a file.
          </p>
        )}
      </div>
      {state.thinking && <p class="quiet thinking">Thinking…</p>}
    </div>
  );
}

/** The moves offered by name, and what else there is to decide outside the board. */
function Choices({ game, state, view }: { game: Game; state: TableState; view: View }) {
  if (view.over) {
    return (
      <div class="buttons">
        <button type="button" class="main" onClick={() => void game.restart()}>
          Play again
        </button>
        <button type="button" onClick={() => back()}>
          Library
        </button>
      </div>
    );
  }
  if (state.paused && view.computer) {
    return (
      <button type="button" class="main" onClick={() => void game.resume()}>
        Let the computer play
      </button>
    );
  }
  if (view.players.length > 0 && view.players.every(({ seat }) => seat === 'computer')) {
    return (
      <button type="button" onClick={() => game.pause()}>
        Pause
      </button>
    );
  }
  if (!view.choices.length) return null;
  return (
    <ul class={view.choices.length > 4 ? 'many' : 'few'} aria-label="Choices">
      {view.choices.map((choice) => (
        <li key={choice.number}>
          <button type="button" class="main" onClick={() => void game.play(choice.number)}>
            {choice.label}
          </button>
        </li>
      ))}
    </ul>
  );
}

function Pass({ view, busy, ready }: { view: View; busy: boolean; ready: () => void }) {
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => button.current?.focus(), []);
  const player = view.players.find((each) => each.number === view.passTo);
  const name = player?.name ?? `Player ${view.passTo}`;
  return (
    <main class="notice pass" data-world={view.scene.world}>
      <div role="status">
        <h1>{name}’s turn</h1>
      </div>
      {/* While the last move is still being stored, nothing can be done. */}
      <button type="button" class="main" ref={button} aria-disabled={busy} onClick={ready}>
        I am {name}
      </button>
      <button type="button" class="plain" onClick={() => back()}>
        Library
      </button>
    </main>
  );
}
