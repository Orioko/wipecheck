import { mock } from 'node:test';
import type { BackupProgress } from '../../web/src/types.ts';
import { createAnswers, type Act } from '../demo/src/answers.ts';
import { createNewPc, createOldPc } from '../demo/src/disk/pcs.ts';
import { Outside } from '../demo/src/outside/Outside.ts';

/** The demo takes its time so that people can watch. Nobody watches here. */
const wait = globalThis.setTimeout;
const faster = (callback: () => void, milliseconds: number) => wait(callback, milliseconds / 40);
mock.method(globalThis, 'setTimeout', faster as typeof setTimeout);

export function startDemo(act: Act = 'before') {
  const outside = new Outside();
  const disk = act === 'after' ? createNewPc() : createOldPc();
  const answers = createAnswers({ act, language: null, theme: 'system', onTheme: () => {}, disk, outside });
  const progress: BackupProgress[] = [];
  const onProgress = { onmessage: (step: BackupProgress) => progress.push(step) };
  const ask = async <Result>(command: string, args: object = {}) =>
    (await answers[command]!({ ...args, onProgress })) as Result;

  /** Presses a button that opens a window, and closes the window with this answer. */
  async function askAndChoose<Result>(folder: string | null, command: string, args: object = {}): Promise<Result> {
    const asked = ask<Result>(command, args);
    outside.getWindows().at(-1)!.leave(folder);
    return asked;
  }

  return { answers, ask, askAndChoose, progress, disk, outside };
}
