/** Pieces that several screens use. */
import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';

import { quote } from '../app/files.ts';
import { navigate } from '../app/navigation.ts';
import { address, type Route } from '../app/route.ts';
import { complaint, picture } from '../app/services.ts';
import { dark } from '../app/settings.ts';
import { useStore } from '../app/store.ts';
import type {
  About,
  Failure,
  Night,
  Picture,
  Player,
  Seat,
  TextFile,
  View,
} from '../engine/protocol.ts';
import { APP_NAME } from '../name.ts';
import { PictureArt } from '../paint/Picture.tsx';
import { Lying } from '../paint/Lying.tsx';
import { Shapes } from '../paint/Shapes.tsx';
import { colour } from '../paint/ink.ts';
import { Icon, type Sign } from './Icon.tsx';

/** A link to another screen, which the way back leads through. */
export function Link({
  to,
  class: look,
  world,
  children,
}: {
  to: Route;
  class?: string;
  /** The world of colours that it is in. */
  world?: string | undefined;
  children: ComponentChildren;
}) {
  return (
    <a
      class={look}
      data-world={world}
      href={address(to)}
      onClick={(event) => {
        if (event.metaKey || event.ctrlKey || event.shiftKey) return;
        event.preventDefault();
        navigate(to);
      }}
    >
      {children}
    </a>
  );
}

/** A button that only shows a sign. Its name is for screen readers and the pointer. */
export const RoundButton = ({
  sign,
  name,
  act,
  class: look = '',
}: {
  sign: Sign;
  name: string;
  act: () => void;
  class?: string;
}) => (
  <button type="button" class={`round ${look}`} aria-label={name} title={name} onClick={act}>
    <Icon of={sign} />
  </button>
);

/** The dot in a player's colour, or a piece of theirs where another player has the same colour. */
export function Swatch({
  player,
  night,
}: {
  player: Player | undefined;
  night: Night | undefined;
}) {
  const inks = useStore(dark) ? night : undefined;
  if (!player?.token) {
    const shown = player ? colour(player.colour, inks) : 'transparent';
    return <span class="swatch" style={{ backgroundColor: shown }} />;
  }
  return (
    <svg class="token" viewBox="-0.5 -0.5 1 1" aria-hidden="true" focusable="false">
      <Shapes shapes={player.token} night={inks} />
    </svg>
  );
}

const near = new Map<Element, (near: boolean) => void>();
let observer: IntersectionObserver | undefined;

/** Whether an element is on the screen or close to it. */
function useNear() {
  const ref = useRef<HTMLSpanElement>(null);
  const [isNear, setNear] = useState(false);
  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    observer ??= new IntersectionObserver(
      (entries) => {
        for (const entry of entries) near.get(entry.target)?.(entry.isIntersecting);
      },
      { rootMargin: '600px' },
    );
    near.set(element, setNear);
    observer.observe(element);
    return () => {
      observer?.unobserve(element);
      near.delete(element);
    };
  }, []);
  return [ref, isNear] as const;
}

/**
 * The board of a game: as it stands, if that is known, or else as it opens in the library, by its
 * place there. It is only painted while it can be seen.
 */
export function Thumbnail({
  at,
  standing,
  lying,
}: {
  at: number | undefined;
  standing?: Picture | undefined;
  /** Whether it lies on a table, seen from the side, and not seen from above. */
  lying?: boolean;
}) {
  const [ref, isNear] = useNear();
  const [opening, setOpening] = useState<Picture | null>(null);
  const shown = standing ?? opening;
  useEffect(() => {
    if (!isNear || at === undefined || standing) return;
    let wanted = true;
    picture(at).then(
      (found) => wanted && setOpening(found),
      () => {},
    );
    return () => {
      wanted = false;
    };
  }, [isNear, at, standing]);
  return (
    <span class="thumbnail" ref={ref} data-painted={isNear && shown ? '' : undefined}>
      {isNear &&
        shown &&
        (lying ? (
          <Lying width={shown.width} height={shown.height}>
            <PictureArt of={shown} lying />
          </Lying>
        ) : (
          <PictureArt of={shown} />
        ))}
    </span>
  );
}

const HEADINGS: Partial<Record<Failure['kind'], string>> = {
  text: 'There is a mistake in this file',
  unsupported: 'This game cannot be played yet',
  tooMuch: 'This game asks for more than the app allows',
  cancelled: 'Stopped',
  missing: 'This game is not here',
};

/** The last thing that could not be done with files or saved games. */
export function Complaint() {
  const message = useStore(complaint);
  return message ? (
    <p class="danger-text" role="alert">
      {message}
    </p>
  ) : null;
}

/** What happened, where, and what can be done about it. */
export function Problem({
  failure,
  heading,
  files = [],
  children,
}: {
  failure: Failure;
  /** What to say if the kind of failure does not say it better. */
  heading?: string | undefined;
  /** The player's own files, to show the line that a mistake is in. */
  files?: TextFile[] | undefined;
  children?: ComponentChildren;
}) {
  const { kind, message, stage, file, line, column, definition } = failure;
  // A game of the library that the engine cannot read is not the player's mistake.
  const known = kind === 'text' && !files.length ? HEADINGS.unsupported : HEADINGS[kind];
  const lacking = files.length > 0 && definition !== undefined && 'This game needs another file';
  const source = files.find(({ name }) => name === file);
  const quoted = source && line !== undefined && quote(source.text, line, column);
  return (
    <div class="problem" role="alert">
      <h3>{lacking || (known ?? heading ?? 'Something went wrong')}</h3>
      <p>{message}</p>
      {stage !== undefined && <p class="quiet">{stage}</p>}
      {file !== undefined && line !== undefined && (
        <p class="quiet">
          {file}, line {line}
          {column !== undefined && `, column ${column}`}
        </p>
      )}
      {quoted && <pre>{quoted}</pre>}
      {children}
    </div>
  );
}

/** A panel over the screen, which holds the focus until it is closed. */
export function Sheet({
  title,
  close,
  plain,
  children,
}: {
  title: string;
  close: () => void;
  /** Leaves out the button to close it, if there are others that do. */
  plain?: boolean;
  children: ComponentChildren;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  /** Whether the press began beside the sheet. Text can be selected past its edge. */
  const beside = useRef(false);
  useEffect(() => {
    const dialog = ref.current;
    const before = document.activeElement;
    if (dialog && !dialog.open) dialog.showModal();
    return () => {
      dialog?.close();
      // The browser does not find the way back from a sheet that is gone.
      if (before instanceof HTMLElement && before.isConnected)
        before.focus({ preventScroll: true });
    };
  }, []);
  return (
    <dialog
      class="sheet"
      ref={ref}
      aria-label={title}
      onCancel={(event) => {
        event.preventDefault();
        close();
      }}
      onPointerDown={(event) => (beside.current = event.target === ref.current)}
      onClick={(event) => beside.current && event.target === ref.current && close()}
    >
      <div class="sheet-body">
        <header class="bar-top">
          <h2>{title}</h2>
          {!plain && <RoundButton sign="close" name="Close" act={close} />}
        </header>
        {children}
      </div>
    </dialog>
  );
}

/** Asks before something that cannot be taken back. */
export function Confirm({
  title,
  detail,
  action,
  danger,
  act,
  close,
}: {
  title: string;
  /** What will be lost. */
  detail: string;
  action: string;
  danger?: boolean;
  act: () => void;
  close: () => void;
}) {
  return (
    <Sheet title={title} close={close} plain>
      <p>{detail}</p>
      <div class="buttons">
        <button type="button" class={danger ? 'danger' : 'main'} onClick={act}>
          {action}
        </button>
        <button type="button" onClick={close}>
          Cancel
        </button>
      </div>
    </Sheet>
  );
}

/** What a game is and how it is played. */
export function Story({ about }: { about: About }) {
  return (
    <>
      {about.description && <p class="text">{about.description}</p>}
      {about.rules && (
        <>
          <h3>How to play</h3>
          <p class="text">{about.rules}</p>
        </>
      )}
    </>
  );
}

/** Who makes the moves of each player. */
export function SeatMenus({
  view,
  seats,
  choose,
}: {
  view: View;
  seats: Seat[];
  choose: (seats: Seat[]) => void;
}) {
  return view.players.map((player, at) => (
    <label key={player.number} class="row">
      <span>{player.name}</span>
      <select
        value={seats[at]}
        onChange={(event) => choose(seats.with(at, event.currentTarget.value as Seat))}
      >
        <option value="human">Person</option>
        <option value="computer">Computer</option>
      </select>
    </label>
  ));
}

export const Unable = () => (
  <main class="notice">
    <h1>This browser cannot run {APP_NAME}</h1>
    <p role="alert">Update it, or use a current Chrome, Edge, Firefox or Safari.</p>
  </main>
);
