/** Look and feel, what is kept on this device, and credits. */
import { useState } from 'preact/hooks';

import { back } from '../app/navigation.ts';
import { complaint, loadStored, stored } from '../app/services.ts';
import { settings, type Settings as Choices } from '../app/settings.ts';
import { storage } from '../app/storage.ts';
import { useStore } from '../app/store.ts';
import { kept } from '../app/words.ts';
import { APP_NAME } from '../name.ts';
import { Complaint, Confirm, RoundButton } from './common.tsx';
import { Report } from './Report.tsx';

export function Settings() {
  const { appearance, hints, coordinates, animation } = useStore(settings);
  const games = useStore(stored);
  const [asking, setAsking] = useState(false);
  const [reporting, setReporting] = useState(false);
  return (
    <main class="settings">
      <header class="head">
        <RoundButton sign="back" name="Back to the library" act={() => back()} />
        <h1>Settings</h1>
      </header>
      <label class="row">
        <span>Appearance</span>
        <select
          value={appearance}
          onChange={(event) =>
            settings.change({ appearance: event.currentTarget.value as Choices['appearance'] })
          }
        >
          <option value="system">Same as the system</option>
          <option value="light">Light</option>
          <option value="dark">Dark</option>
        </select>
      </label>
      <label class="row">
        <span>Show where pieces can go</span>
        <input
          type="checkbox"
          class="switch"
          checked={hints}
          onChange={(event) => settings.change({ hints: event.currentTarget.checked })}
        />
      </label>
      <label class="row">
        <span>Show coordinates</span>
        <input
          type="checkbox"
          class="switch"
          checked={coordinates}
          onChange={(event) => settings.change({ coordinates: event.currentTarget.checked })}
        />
      </label>
      <label class="row">
        <span>Animation</span>
        <input
          type="checkbox"
          class="switch"
          checked={animation}
          onChange={(event) => settings.change({ animation: event.currentTarget.checked })}
        />
      </label>

      <h2>On this device</h2>
      <p>{kept(games)}. Nothing leaves this device.</p>
      <button
        type="button"
        class="danger-text"
        disabled={!games.length}
        onClick={() => setAsking(true)}
      >
        Delete all saved games
      </button>
      <Complaint />
      {asking && (
        <Confirm
          title="Delete all saved games?"
          detail="They cannot be brought back."
          action="Delete all"
          danger
          act={() => {
            setAsking(false);
            void storage
              .clear()
              .catch(() => complaint.set('The saved games could not be deleted.'))
              .then(loadStored);
          }}
          close={() => setAsking(false)}
        />
      )}

      <h2>Help</h2>
      <p>
        To report a problem in a game, open that game and choose More. The report then says what was
        played.
      </p>
      <button type="button" onClick={() => setReporting(true)}>
        Report a problem
      </button>
      {reporting && <Report close={() => setReporting(false)} />}
      <p class="quiet">Version {__RELEASE__}</p>

      <h2>Credits and licence</h2>
      <p>
        {APP_NAME} is for Ludii game files. Ludii is an initiative by Cameron Browne 2017-2023 (
        <a href="http://ludii.games" target="_blank" rel="noreferrer noopener">
          ludii.games
        </a>
        ,{' '}
        <a href="http://github.com/Ludeme/Ludii" target="_blank" rel="noreferrer noopener">
          github.com/Ludeme/Ludii
        </a>
        ), developed as part of the ERC-funded Digital Ludeme Project (
        <a href="http://ludeme.eu" target="_blank" rel="noreferrer noopener">
          ludeme.eu
        </a>
        ). The authors of Ludii have not made or endorsed this app.
      </p>
      <p>
        This app and its games are shared under the{' '}
        <a
          href="https://creativecommons.org/licenses/by-nc-nd/4.0/"
          target="_blank"
          rel="noreferrer noopener"
        >
          Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 licence
        </a>
        . Each game names its own authors and sources. The website is built with Preact (MIT
        licence).
      </p>
      <p>
        <a href="./third-party.txt" target="_blank" rel="noreferrer noopener">
          Software licences
        </a>
      </p>
    </main>
  );
}
