/** The card of a tutorial: what it says about the game, and what can be done next. */
import { useEffect, useRef } from 'preact/hooks';

import { back } from '../app/navigation.ts';
import { play, usual } from '../app/services.ts';
import type { Table as Game, TableState } from '../app/table.ts';
import type { Lesson, View } from '../engine/protocol.ts';
import { Icon } from './Icon.tsx';

export function Coach({
  game,
  state,
  view,
  lesson,
  report,
}: {
  game: Game;
  state: TableState;
  view: View;
  lesson: Lesson;
  report: () => void;
}) {
  const card = useRef<HTMLElement>(null);
  // A new card is read from its top.
  useEffect(() => {
    card.current?.parentElement?.scrollTo(0, 0);
  }, [lesson.step, lesson.heading]);

  const act = (what: Lesson['buttons'][number]['act']) => {
    if (what === 'leave') return back();
    if (what === 'play') {
      const { game: origin, options, ruleset } = game.stored.save;
      return void play(origin, { options, ruleset }, usual(view.players.length), true);
    }
    return void game.coach(what);
  };
  // Moves that are not made on the board, such as passing.
  const offered = (lesson.step === 'play' || lesson.step === 'win') && !view.over;

  return (
    <section class="coach" aria-label="Tutorial" data-step={lesson.step} ref={card}>
      <div class="said" role="status">
        <h2>{lesson.heading}</h2>
        {lesson.lines.map((line, at) => (
          <p key={`${at} ${line}`}>{line}</p>
        ))}
        {view.notes.map((note) => (
          <p key={note}>{note}</p>
        ))}
        {lesson.quote && (
          <figure>
            <blockquote>{lesson.quote.text}</blockquote>
            <figcaption class="quiet">{lesson.quote.from}</figcaption>
          </figure>
        )}
        {state.notice && <p class="quiet">{state.notice}</p>}
      </div>
      {state.busy && <p class="quiet working">Working it out…</p>}
      <div class="buttons">
        {lesson.buttons.map((button) => (
          <button
            key={button.act}
            type="button"
            class={button.main ? 'main' : undefined}
            aria-disabled={state.busy}
            onClick={() => act(button.act)}
          >
            {button.label}
          </button>
        ))}
        {offered &&
          view.choices.map((choice) => (
            <button key={choice.number} type="button" onClick={() => void game.play(choice.number)}>
              {choice.label}
            </button>
          ))}
      </div>
      <footer>
        <ul class="goals" aria-label="What you have seen">
          {lesson.goals.map((goal) => (
            <li key={goal.label} class={goal.done ? 'done' : undefined}>
              <Icon of={goal.done ? 'done' : 'todo'} />
              {goal.label}
              <span class="sr-only">{goal.done ? ', seen' : ', not seen yet'}</span>
            </li>
          ))}
        </ul>
        <button type="button" class="plain quiet" onClick={report}>
          Something wrong here?
        </button>
      </footer>
    </section>
  );
}
