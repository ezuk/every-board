/** Everything about a game, and what to choose before playing it. */
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';

import { read } from '../app/files.ts';
import { back } from '../app/navigation.ts';
import {
  PLAIN,
  engine,
  library,
  own,
  learn,
  play,
  take,
  usual,
  type Selection,
} from '../app/services.ts';
import { useStore } from '../app/store.ts';
import { failureOf, seed } from '../app/table.ts';
import { fitting, players } from '../app/words.ts';
import type {
  About,
  Failure,
  Listing,
  Origin,
  Page,
  Results,
  Seat,
  View,
} from '../engine/protocol.ts';
import { complete, nothingKept } from '../engine/scene.ts';
import { Lying } from '../paint/Lying.tsx';
import { PanelArt } from '../paint/Panel.tsx';
import { Problem, RoundButton, SeatMenus, Story, Thumbnail } from './common.tsx';
import { Icon } from './Icon.tsx';
import { Report } from './Report.tsx';
import { accepted } from './Library.tsx';

interface Loaded {
  page?: Page | undefined;
  /** The opening position and the players, once the game has been set up. */
  preview?: Results['view'] | undefined;
  failure?: Failure | undefined;
  /** Whether these still belong to what was chosen before. */
  loading: boolean;
}

/** Reads the page of a game, and sets it up to show how it starts. */
function useGame(origin: Origin, selection: Selection, attempt: number): Loaded {
  const [loaded, setLoaded] = useState<Loaded>({ loading: true });
  useEffect(() => {
    let wanted = true;
    const show = (next: Partial<Loaded>) =>
      wanted && setLoaded((before) => ({ ...before, ...next }));
    show({ failure: undefined, loading: true });
    const load = async () => {
      show({ page: await engine.send('page', { game: origin, ...selection }) });
      if (!wanted) return;
      const game = { game: origin, ...selection, seats: [], seed: seed() };
      const opened = await engine.send('open', game);
      show({ preview: opened, loading: false });
      // If the engine has been replaced since, the session is gone already.
      await engine.send('close', { session: opened.session }).catch(() => {});
    };
    load().catch((error: unknown) =>
      show({ failure: failureOf(error), preview: undefined, loading: false }),
    );
    return () => {
      wanted = false;
    };
  }, [origin, selection, attempt]);
  return loaded;
}

export function GamePage({ id }: { id?: string }) {
  const { games } = useStore(library);
  const mine = useStore(own);
  const found = games.find(({ game }) => game.id === id);
  const origin = useMemo<Origin | null>(
    () => (id !== undefined ? { pack: id } : mine && { own: mine }),
    [id, mine],
  );
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => heading.current?.focus(), [origin]);
  return (
    <div
      class="page"
      role="dialog"
      aria-labelledby="game-name"
      onKeyDown={(event) => event.key === 'Escape' && back()}
    >
      <RoundButton class="leave" sign="close" name="Close" act={() => back()} />
      {origin ? (
        <Details
          key={id ?? mine?.file.text}
          origin={origin}
          heading={heading}
          name={found?.game.name}
          listing={found?.game}
          at={found?.at}
        />
      ) : (
        <div class="details">
          <h2 id="game-name" tabIndex={-1} ref={heading}>
            No file is open
          </h2>
          <p>Files you open are not kept. Open the file again from the library.</p>
        </div>
      )}
    </div>
  );
}

function Details({
  origin,
  heading,
  name,
  listing,
  at,
}: {
  origin: Origin;
  heading: { current: HTMLHeadingElement | null };
  name: string | undefined;
  listing: Listing | undefined;
  at: number | undefined;
}) {
  const [selection, setSelection] = useState(PLAIN);
  const [chosen, setChosen] = useState<Seat[]>([]);
  const [starting, setStarting] = useState(false);
  const [refused, setRefused] = useState<Failure>();
  const [attempt, setAttempt] = useState(0);
  const [reporting, setReporting] = useState(false);
  const { page, preview, failure = refused, loading } = useGame(origin, selection, attempt);
  const files = 'own' in origin ? [origin.own.file, ...origin.own.definitions] : [];
  const title =
    name ??
    page?.name ??
    files[0]?.name.replace(/\.lud$/i, '') ??
    (failure ? 'Unknown game' : 'Loading…');
  const others = page?.about.aliases ?? listing?.aliases ?? [];
  const seats = usual(preview?.view.players.length ?? 0).map((seat, at) => chosen[at] ?? seat);

  const count = preview?.view.players.length ?? listing?.players ?? 0;
  const facts = [listing?.kind, count > 0 && players(count)].filter(Boolean).join(', ');

  const start = async (teaching: boolean) => {
    setStarting(true);
    setRefused(undefined);
    try {
      // The table takes the place of this page, so that going back leads to the library.
      await (teaching ? learn(origin, selection, true) : play(origin, selection, seats, true));
    } catch (error) {
      setRefused(failureOf(error));
    } finally {
      setStarting(false);
    }
  };

  return (
    <div class="about" data-world={preview?.view.scene.world ?? listing?.world}>
      {(preview ?? at !== undefined) && <Preview preview={preview} at={at} />}
      <div class="details">
        <header>
          <h2 id="game-name" tabIndex={-1} ref={heading} style={fitting(title)}>
            {title}
          </h2>
          {facts && <p class="quiet">{facts}</p>}
        </header>
        {failure && (
          <Problem failure={failure} files={files}>
            {files.length > 0 && failure.definition !== undefined && <MoreFiles />}
            {(failure.kind === 'cancelled' || failure.kind === 'broken') && (
              <button
                type="button"
                onClick={() => {
                  setRefused(undefined);
                  setAttempt(attempt + 1);
                }}
              >
                Try again
              </button>
            )}
            <button type="button" onClick={() => setReporting(true)}>
              Report a problem
            </button>
          </Problem>
        )}
        {failure && reporting && (
          <Report
            subject={() =>
              Promise.resolve({ game: origin, ...selection, trouble: failure.message })
            }
            close={() => setReporting(false)}
          />
        )}
        {preview && preview.view.players.length > 0 && (
          <WhoPlays view={preview.view} seats={seats} choose={setChosen} />
        )}
        <div class="play">
          <button
            type="button"
            class="main"
            disabled={loading || !!failure || starting}
            onClick={() => void start(false)}
          >
            <Icon of="play" />
            Play
          </button>
          {count > 0 && (
            <button
              type="button"
              class="learn"
              disabled={loading || !!failure || starting}
              onClick={() => void start(true)}
            >
              <Icon of="learn" />
              Learn to play
            </button>
          )}
        </div>
        {(loading || starting) && <p class="quiet waiting">Setting up the board…</p>}
        {page && (
          <Choices
            page={page}
            choose={(next) => {
              setRefused(undefined);
              setSelection(next);
            }}
          />
        )}
        {others.length > 0 && <p class="quiet">Also called {others.join(', ')}</p>}
        {page && <Story about={page.about} />}
        {page && <Credits about={page.about} />}
        {page && (
          <details>
            <summary>Show the game file</summary>
            <pre class="file">{page.text}</pre>
          </details>
        )}
      </div>
    </div>
  );
}

/** The usual ways to play at a glance, and each player one by one for those who want more. */
function WhoPlays({
  view,
  seats,
  choose,
}: {
  view: View;
  seats: Seat[];
  choose: (seats: Seat[]) => void;
}) {
  const all = (seat: Seat) => seats.map(() => seat);
  const ways: [string, Seat[]][] = [
    ['Computer', all('computer').with(0, 'human')],
    [seats.length > 2 ? 'Friends' : 'A friend', all('human')],
    ['Just watch', all('computer')],
  ];
  return (
    <fieldset>
      <legend>Who plays</legend>
      {view.computerRefusal && <p class="quiet">{view.computerRefusal}</p>}
      {!view.computerRefusal && seats.length > 1 && (
        <>
          <div class="ways">
            {ways.map(([name, way]) => (
              <button
                key={name}
                type="button"
                aria-pressed={way.every((seat, at) => seat === seats[at])}
                onClick={() => choose(way)}
              >
                {name}
              </button>
            ))}
          </div>
          <details>
            <summary>Choose for each player</summary>
            <SeatMenus view={view} seats={seats} choose={choose} />
          </details>
        </>
      )}
      {!view.computerRefusal && seats.length === 1 && (
        <SeatMenus view={view} seats={seats} choose={choose} />
      )}
    </fieldset>
  );
}

function Preview({
  preview,
  at,
}: {
  preview: Results['view'] | undefined;
  at: number | undefined;
}) {
  const scene = preview && complete(preview.view.scene, nothingKept()).scene;
  const table = scene?.panels[0];
  // Nothing lies on some tables at first. The picture in the library then shows what is beside it.
  const isBare = !table?.pieces.length && !table?.backdrop?.length;
  const beside = scene?.panels.find(({ pieces }) => pieces.length);
  const board = isBare ? at === undefined && beside : table;
  if (!scene || !board) {
    return <div class="preview">{at !== undefined && <Thumbnail at={at} lying />}</div>;
  }
  return (
    <div class="preview">
      <Lying width={board.width} height={board.height}>
        <PanelArt
          panel={{ ...board, under: [], over: [], pieces: board.pieces }}
          drawings={scene.drawings}
          night={scene.night}
          window={{ x: 0, y: 0, width: board.width, height: board.height }}
          hints={false}
          number={0}
          clip={false}
          lying
        />
      </Lying>
    </div>
  );
}

function MoreFiles() {
  return (
    <label class="button">
      Add .def files
      <input
        type="file"
        multiple
        accept={accepted}
        class="sr-only"
        onChange={(event) => void read([...(event.currentTarget.files ?? [])]).then(take)}
      />
    </label>
  );
}

function Choices({ page, choose }: { page: Page; choose: (selection: Selection) => void }) {
  if (!page.options.length && !page.rulesets.length) return null;
  return (
    <fieldset>
      <legend>Options</legend>
      {page.rulesets.length > 0 && (
        <label class="row">
          <span>Ruleset</span>
          <select
            value={page.ruleset === null ? '' : String(page.ruleset)}
            onChange={(event) =>
              choose({ options: [], ruleset: Number(event.currentTarget.value) })
            }
          >
            {page.ruleset === null && <option value="">Your own choices</option>}
            {page.rulesets.map((ruleset) => (
              <option key={ruleset.number} value={String(ruleset.number)}>
                {ruleset.name}
              </option>
            ))}
          </select>
        </label>
      )}
      {page.options.map((group, number) => (
        <label key={group.heading} class="row">
          <span>{group.heading}</span>
          <select
            value={group.items[group.chosen]?.id}
            onChange={(event) => {
              const options = page.options.map((each, at) =>
                at === number ? event.currentTarget.value : each.items[each.chosen]?.id,
              );
              choose({ options: options.filter((id) => id !== undefined), ruleset: null });
            }}
          >
            {group.items.map((item) => (
              <option key={item.id} value={item.id} title={item.description}>
                {item.label}
              </option>
            ))}
          </select>
          {group.items[group.chosen]?.description && (
            <span class="quiet wide">{group.items[group.chosen]?.description}</span>
          )}
        </label>
      ))}
    </fieldset>
  );
}

function Credits({ about }: { about: About }) {
  const facts = [
    ['Origin', about.origin],
    ['Date', about.date],
    ['Author', about.author],
    ['Publisher', about.publisher],
    ['Described by', about.credit],
  ].filter(([, value]) => value);
  if (!facts.length && !about.sources.length) return null;
  return (
    <>
      <h3>About this game</h3>
      <dl>
        {facts.map(([term, value]) => (
          <div key={term}>
            <dt class="quiet">{term}</dt>
            <dd class="text">{value}</dd>
          </div>
        ))}
        {about.sources.length > 0 && (
          <div>
            <dt class="quiet">Sources</dt>
            {about.sources.map((source, number) => (
              <dd key={number} class="text">
                {source.link && /^https?:\/\//.test(source.link) ? (
                  <a href={source.link} target="_blank" rel="noreferrer noopener">
                    {source.text}
                  </a>
                ) : (
                  source.text
                )}
              </dd>
            ))}
          </div>
        )}
      </dl>
    </>
  );
}
