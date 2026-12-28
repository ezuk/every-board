/** The first screen: a wall of boards, with search, games in progress and opening files. */
import { useMemo, useRef, useState } from 'preact/hooks';

import { read } from '../app/files.ts';
import { navigate } from '../app/navigation.ts';
import { EVERYTHING, find, type Indexed } from '../app/search.ts';
import {
  PLAIN,
  filter,
  library,
  loadLibrary,
  play,
  stored,
  take,
  takeText,
  usual,
} from '../app/services.ts';
import { isSave, type Stored } from '../app/storage.ts';
import { useStore } from '../app/store.ts';
import { fitting, moves, players, written } from '../app/words.ts';
import { APP_NAME } from '../name.ts';
import { Complaint, Link, RoundButton, Sheet, Thumbnail } from './common.tsx';
import { Icon } from './Icon.tsx';

const line = (kind: string, count: number) =>
  [kind, count > 0 && players(count)].filter(Boolean).join(', ');

/** `.json` is for games saved before saved games had an ending of their own. */
export const accepted = '.lud,.def,.ludsave,.json,.txt';

export function Library() {
  const { games, first, known, failed } = useStore(library);
  const chosen = useStore(filter);
  const found = find(games, chosen);
  const narrowed = chosen.words || chosen.kind || chosen.players;
  return (
    <main class="library">
      <header class="masthead">
        <h1>{APP_NAME}</h1>
        <Search count={games.length} />
        <Own />
        <Link class="round" to={{ screen: 'settings' }}>
          <Icon of="settings" />
          <span class="sr-only">Settings</span>
        </Link>
      </header>
      <Complaint />
      {!narrowed && <Heroes games={games} first={first} />}
      <Kinds games={games} />
      {!narrowed && known.length > 0 && (
        <section aria-labelledby="known">
          <h2 id="known">Well known</h2>
          <Cards games={known} />
        </section>
      )}
      <section aria-labelledby="all">
        <div class="heading">
          <h2 id="all">{narrowed ? 'Found' : 'All games'}</h2>
          <p class="quiet count" role="status">
            {games.length ? (found.length === 1 ? '1 game' : `${written(found.length)} games`) : ''}
          </p>
        </div>
        {failed && (
          <div role="alert" class="aside">
            <p>The games could not be loaded. Check the connection.</p>
            <button type="button" onClick={() => void loadLibrary()}>
              Try again
            </button>
          </div>
        )}
        {!games.length && !failed && <p class="quiet">Loading the games…</p>}
        {games.length > 0 && !found.length && (
          <div class="aside">
            <p>No game fits.</p>
            <button type="button" onClick={() => filter.set(EVERYTHING)}>
              Show all games
            </button>
          </div>
        )}
        <Cards games={found} />
      </section>
    </main>
  );
}

function Search({ count }: { count: number }) {
  const { words } = useStore(filter);
  return (
    <search class="search">
      <Icon of="search" />
      <input
        type="search"
        aria-label="Search games"
        placeholder={count ? `Search ${written(count)} games` : 'Search games'}
        autocomplete="off"
        value={words}
        onInput={(event) => filter.change({ words: event.currentTarget.value })}
      />
    </search>
  );
}

/** What to choose from: the kinds, those with the most games first, and the numbers of players. */
function Kinds({ games }: { games: Indexed }) {
  const { kind, players: count } = useStore(filter);
  const [kinds, counts] = useMemo(() => {
    const many = new Map<string, number>();
    for (const { game } of games) many.set(game.kind, (many.get(game.kind) ?? 0) + 1);
    const numbers = [...new Set(games.map(({ game }) => game.players))].filter((each) => each > 0);
    return [
      [...many].filter(([each]) => each).sort(([, a], [, b]) => b - a),
      numbers.sort((a, b) => a - b),
    ];
  }, [games]);
  if (!games.length) return null;
  return (
    <div class="kinds" role="group" aria-label="Kind of game">
      <button type="button" aria-pressed={!kind} onClick={() => filter.change({ kind: '' })}>
        All kinds
      </button>
      {kinds.map(([each]) => (
        <button
          key={each}
          type="button"
          aria-pressed={kind === each}
          onClick={() => filter.change({ kind: kind === each ? '' : each })}
        >
          {each}
        </button>
      ))}
      <select
        class={count ? 'on' : undefined}
        aria-label="Number of players"
        value={String(count)}
        onChange={(event) => filter.change({ players: Number(event.currentTarget.value) })}
      >
        <option value="0">Any players</option>
        {counts.map((each) => (
          <option key={each} value={String(each)}>
            {players(each)}
          </option>
        ))}
      </select>
    </div>
  );
}

/** Opening a file, or a text that was copied. */
function Own() {
  const input = useRef<HTMLInputElement>(null);
  const [pasting, setPasting] = useState(false);
  return (
    <div class="own" role="group" aria-label="Your own games">
      <button
        type="button"
        class="soft"
        title="Ludii games (.lud, .def) and saved games"
        onClick={() => input.current?.click()}
      >
        <Icon of="file" />
        Open a file
      </button>
      <button type="button" class="soft" onClick={() => setPasting(true)}>
        <Icon of="paste" />
        Paste a game
      </button>
      <input
        ref={input}
        type="file"
        multiple
        accept={accepted}
        hidden
        data-testid="file"
        onChange={(event) => {
          const { files } = event.currentTarget;
          const chosen = [...(files ?? [])];
          event.currentTarget.value = '';
          if (chosen.length) void read(chosen).then(take);
        }}
      />
      {pasting && <Paste close={() => setPasting(false)} />}
    </div>
  );
}

/** Where to begin: games in progress or a good first game, and one that nobody would look for. */
function Heroes({ games, first }: { games: Indexed; first: string }) {
  const kept = useStore(stored).filter((game) => !game.over);
  const begin = games.find(({ game }) => game.id === first);
  if (!games.length && !kept.length) return null;
  return (
    <div class="heroes">
      {kept.length > 0 ? <Continue games={games} kept={kept} /> : begin && <First of={begin} />}
      {games.length > 1 && <Surprise games={games} />}
    </div>
  );
}

function First({ of: { game, at } }: { of: Indexed[number] }) {
  const [starting, setStarting] = useState(false);
  const start = async () => {
    setStarting(true);
    try {
      await play({ pack: game.id }, PLAIN, usual(game.players));
    } catch {
      // The page of the game says what is wrong.
      navigate({ screen: 'game', id: game.id });
    }
    setStarting(false);
  };
  return (
    <section class="hero" data-world={game.world} aria-label="Begin here">
      <Thumbnail at={at} lying />
      <div class="words-on">
        <p>New here? Begin with</p>
        <h2 style={fitting(game.name)}>{game.name}</h2>
        <button type="button" class="main" disabled={starting} onClick={() => void start()}>
          <Icon of="play" />
          Try a game
        </button>
      </div>
    </section>
  );
}

/** A game out of all of them, by chance. */
function Surprise({ games }: { games: Indexed }) {
  const any = () => Math.floor(Math.random() * games.length);
  const [chosen, choose] = useState(any);
  const found = games[chosen % games.length];
  if (!found) return null;
  const { game, at } = found;
  return (
    <section class="hero small" data-world={game.world} aria-label="Something new">
      <Thumbnail key={at} at={at} lying />
      <div class="words-on">
        <p>Something new</p>
        <h2 style={fitting(game.name)}>
          <Link to={{ screen: 'game', id: game.id }}>{game.name}</Link>
        </h2>
        <p class="line">{line(game.kind, game.players)}</p>
      </div>
      <RoundButton sign="other" name="Another game" act={() => choose(any())} />
    </section>
  );
}

function Paste({ close }: { close: () => void }) {
  const [text, setText] = useState('');
  return (
    <Sheet title="Paste a game" close={close}>
      <textarea
        aria-label="Text of the game"
        rows={12}
        spellcheck={false}
        value={text}
        onInput={(event) => setText(event.currentTarget.value)}
      />
      <div class="buttons">
        <button
          type="button"
          class="main"
          disabled={!text.trim()}
          onClick={() => {
            close();
            takeText(text);
          }}
        >
          Open
        </button>
      </div>
    </Sheet>
  );
}

/** The latest game in progress, large, and the others beside each other. */
function Continue({ games, kept }: { games: Indexed; kept: Stored[] }) {
  const known = useMemo(() => new Map(games.map((each) => [each.game.id, each])), [games]);
  const listed = (game: Stored) => (game.game === null ? undefined : known.get(game.game));
  const done = ({ save }: Stored) => (isSave(save) ? moves(save.decisions.length) : 'Damaged');
  const [latest, ...others] = kept;
  if (!latest) return null;
  const world = (game: Stored) => game.picture?.world ?? listed(game)?.game.world;
  return (
    <section class="continue" aria-labelledby="continue">
      <Link class="hero" to={{ screen: 'table', key: latest.key }} world={world(latest)}>
        <Thumbnail at={listed(latest)?.at} standing={latest.picture} lying />
        <span class="words-on">
          <span id="continue">Continue</span>
          <strong style={fitting(latest.name)}>{latest.name}</strong>
          <span class="line">{done(latest)}</span>
          <span class="button main">
            <Icon of="play" />
            Resume
          </span>
        </span>
      </Link>
      {others.length > 0 && (
        <ul>
          {others.map((game) => (
            <li key={game.key}>
              <Link to={{ screen: 'table', key: game.key }} world={world(game)}>
                <Thumbnail at={listed(game)?.at} standing={game.picture} />
                <span class="name">{game.name}</span>
                <span class="quiet">{done(game)}</span>
              </Link>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function Cards({ games }: { games: Indexed }) {
  return (
    <ul class="cards">
      {games.map(({ game, at }) => (
        <li key={game.id}>
          <Link to={{ screen: 'game', id: game.id }} world={game.world}>
            <Thumbnail at={at} />
            <span class="name">{game.name}</span>
            <span class="quiet">{line(game.kind, game.players)}</span>
          </Link>
        </li>
      ))}
    </ul>
  );
}
