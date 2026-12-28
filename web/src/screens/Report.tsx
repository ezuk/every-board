/**
 * Where a player says what went wrong. The engine writes the report, with the game and its moves,
 * and the player sends it. The site itself sends nothing.
 */
import { useEffect, useState } from 'preact/hooks';

import { download } from '../app/files.ts';
import { letter } from '../app/letter.ts';
import { engine } from '../app/services.ts';
import type { Subject } from '../engine/protocol.ts';
import { APP_NAME, reportsTo } from '../name.ts';
import { Sheet } from './common.tsx';

const NOTHING = () => Promise.resolve({});

/** Shares a text as a file where the device can, and says whether it did. */
async function share(name: string, text: string): Promise<boolean> {
  const file = new File([text], `${name}.txt`, { type: 'text/plain' });
  const takesFiles = 'canShare' in navigator && navigator.canShare({ files: [file] });
  const what = takesFiles ? { files: [file], title: name } : { title: name, text };
  try {
    await navigator.share(what);
    return true;
  } catch {
    // Most often the player changed their mind.
    return false;
  }
}

export function Report({
  subject = NOTHING,
  close,
}: {
  /** What the report is about, or nothing in particular. */
  subject?: () => Promise<Subject>;
  close: () => void;
}) {
  const [words, setWords] = useState('');
  const [report, setReport] = useState<{ name: string; text: string }>();
  const [said, setSaid] = useState('');
  useEffect(() => {
    let old = false;
    const app = `${APP_NAME} website ${__RELEASE__}, ${navigator.userAgent}`;
    subject()
      .then((about) => engine.send('report', { ...about, words, app }))
      .then(
        ({ name, text }) => !old && setReport({ name, text }),
        () => !old && setSaid('The report could not be written. Please try again.'),
      );
    return () => {
      old = true;
    };
  }, [words]);
  const copy = (text: string) =>
    navigator.clipboard.writeText(text).then(
      () => setSaid('Copied. Paste it into a message.'),
      () => setSaid('This browser does not allow copying. Save it as a file instead.'),
    );
  // A long report would be cut off in a link, so it is copied and the player pastes it.
  const email = async (name: string, text: string) => {
    const { link, whole } = letter(reportsTo(), name, text);
    if (!whole) await copy(text);
    location.href = link;
  };
  const canShare = 'share' in navigator;
  return (
    <Sheet title="Report a problem" close={close}>
      <label class="words">
        What went wrong?
        <textarea
          rows={4}
          value={words}
          onInput={(event) => setWords(event.currentTarget.value)}
          placeholder="For example: the knight could not jump to f3."
        />
      </label>
      <p class="quiet">
        Nothing is sent until you send it.
        {` Please send it to ${reportsTo()}.`}
      </p>
      <div class="buttons">
        <button
          type="button"
          class="main"
          disabled={!report}
          onClick={() => report && void email(report.name, report.text)}
        >
          Email
        </button>
        {canShare && (
          <button
            type="button"
            disabled={!report}
            onClick={() =>
              report && void share(report.name, report.text).then((done) => done && close())
            }
          >
            Share
          </button>
        )}
        <button type="button" disabled={!report} onClick={() => report && void copy(report.text)}>
          Copy
        </button>
        <button
          type="button"
          disabled={!report}
          onClick={() => {
            if (!report) return;
            download(`${report.name}.txt`, report.text);
            setSaid('Saved with your downloads.');
          }}
        >
          Save as a file
        </button>
      </div>
      <p role="status">{said}</p>
      {report && (
        <details>
          <summary>What the report says</summary>
          <pre>{report.text}</pre>
        </details>
      )}
    </Sheet>
  );
}
