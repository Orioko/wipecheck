import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { mock, test } from 'node:test';
import type { BackupProgress, BackupSummary, FoundCopy, RestoreReport, RestoreSummary, ScanReport } from '../../web/src/types.ts';
import { createAnswers, type Act } from '../demo/src/answers.ts';
import { ITEMS } from '../demo/src/madeUpItems.ts';
import { readOptions } from '../demo/src/options.ts';

const BACKEND = path.resolve(import.meta.dirname, '../../web/src/lib/backend.ts');

/** The demo takes its time so that people can watch. Nobody watches here. */
const wait = globalThis.setTimeout;
const faster = (callback: () => void, milliseconds: number) => wait(callback, milliseconds / 40);
mock.method(globalThis, 'setTimeout', faster as typeof setTimeout);

function startDemo(act: Act = 'before') {
  let leaves = 0;
  const answers = createAnswers({ act, language: null, theme: 'system', onTheme: () => {}, onLeave: () => (leaves += 1) });
  const progress: BackupProgress[] = [];
  const onProgress = { onmessage: (step: BackupProgress) => progress.push(step) };
  const ask = async <Result>(command: string, args: object = {}) =>
    (await answers[command]!({ ...args, onProgress })) as Result;
  return { answers, ask, progress, countLeaves: () => leaves };
}

test('the demo answers every command of the window', () => {
  const code = readFileSync(BACKEND, 'utf8');
  const commands = [...code.matchAll(/\b(?:invoke|invokeWithProgress)(?:<[^(]*>)?\(\s*'(\w+)'/g)].map((match) => match[1]!);
  assert.ok(commands.length > 30);
  const { answers } = startDemo();
  assert.deepEqual([...new Set(commands)].filter((command) => !(command in answers)), []);
});

test('after a copy the next scan knows what is saved', async () => {
  const { ask, progress } = startDemo();
  assert.equal((await ask<ScanReport>('scan')).comparison, null);
  progress.length = 0;

  const summary = await ask<BackupSummary>('backup', { ids: ['ssh', 'env'], destination: 'E:\\wipecheck-backup' });
  assert.deepEqual(summary.saved, ['ssh', 'env']);
  assert.equal(summary.cancelled, false);
  assert.ok(progress.length > 0 && progress.every(({ copiedBytes, totalBytes }) => copiedBytes <= totalBytes));
  assert.deepEqual((await ask<ScanReport>('scan')).comparison?.saved, ['ssh', 'env']);
});

test('what a stopped copy has not reached does not count as saved', async () => {
  const { ask } = startDemo();
  const copying = ask<BackupSummary>('backup', { ids: ['ssh', 'recordings', 'env'], destination: 'E:\\copy' });
  setTimeout(() => void ask('stop_copying'), 1000);
  const summary = await copying;
  assert.equal(summary.cancelled, true);
  assert.deepEqual(summary.saved, ['ssh']);
});

test('the new Windows gets back what was lost, and asks about files that differ', async () => {
  const { ask } = startDemo('after');
  const [copy] = await ask<FoundCopy[]>('find_copies');
  const { items } = await ask<RestoreReport>('open_copy', { id: copy!.id });
  assert.equal(copy!.itemCount, items.length);
  assert.ok(items.every(({ id }) => ITEMS.find((item) => item.id === id)?.fate === 'lost'));

  const kept = await ask<RestoreSummary>('restore', { ids: ['ssh', 'git-config'], replaces: false });
  assert.deepEqual([kept.returned, kept.different.map(({ id }) => id)], [['ssh'], ['git-config']]);
  const replaced = await ask<RestoreSummary>('restore', { ids: ['git-config'], replaces: true });
  assert.deepEqual(replaced.returned, ['git-config']);
});

test('an item that waits for Steam can go back as soon as Steam is there', async () => {
  const { ask } = startDemo('after');
  const findWaiting = async () =>
    (await ask<RestoreReport>('open_copy')).items.filter(({ obstacle }) => obstacle).map(({ id }) => id);
  assert.deepEqual(await findWaiting(), ['screenshots']);
  await ask('install_programs', { ids: ['Valve.Steam'] });
  assert.deepEqual(await findWaiting(), []);
});

test('a button that leads out of the program says so', async () => {
  const { ask, countLeaves } = startDemo();
  assert.equal(await ask('show_item', { id: 'ssh' }), null);
  assert.equal(countLeaves(), 1);
});

test('the address of the demo chooses its part', () => {
  assert.deepEqual(readOptions('?lang=ru&act=after&theme=dark'), { act: 'after', language: 'ru', theme: 'dark' });
  assert.deepEqual(readOptions('?act=other&theme=pink'), { act: 'before', language: null, theme: 'system' });
});
