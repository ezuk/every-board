/** Runs the recordings of a test pack that the report has no outcome for. */
import type { Host } from './host.ts';
import { keyOf, failed, Report, started, TRIES, type Fault, type Outcome } from './report.ts';
import type { Case, Named, TestPack } from './pack.ts';

export interface Run {
  tests: TestPack;
  host: Host;
  /** The first line of the report. */
  header: string;
  fault: Fault | null;
  stop: AbortSignal;
  /** Plays one recording, or gives nothing if stopped. */
  play: (recording: Case, fault: Fault | null) => Promise<Outcome | null>;
  /** Told what the report holds when something in it has changed. */
  changed: (report: Report) => void;
  /** The recording that is running, or nothing. */
  running: (recording: Case | null) => void;
}

export async function run(of: Run): Promise<void> {
  const { tests, host, fault, stop } = of;
  const report = new Report(await host.open(of.header));
  of.changed(report);
  const add = async (line: string) => {
    await host.append(line);
    report.add(line);
    of.changed(report);
  };
  // A fault goes into one recording, the first that it can be put into.
  const target: Named | undefined = fault === 'touch' ? tests.first.touch : tests.first.turn;
  const faulty = fault && target ? keyOf(target) : null;
  if (fault && !faulty) throw new Error('No recording can be broken in this way.');
  for (let file = 0; file < tests.index.files.length; file++) {
    for (const recording of await tests.read(file)) {
      if (stop.aborted) return;
      const key = keyOf(recording);
      if (report.done.has(key)) continue;
      const starts = await host.claim(recording);
      if (starts === null) continue;
      if (starts >= TRIES) {
        await add(JSON.stringify(failed(recording, 'the test ended the app both times')));
        continue;
      }
      await add(started(recording, true));
      of.running(recording);
      const outcome = await of.play(recording, key === faulty ? fault : null);
      of.running(null);
      await add(outcome ? JSON.stringify(outcome) : started(recording, false));
    }
  }
}
