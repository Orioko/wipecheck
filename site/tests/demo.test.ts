import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import type { BackupSummary, FoundCopy, RestoreReport, RestoreSummary, ScanReport } from '../../web/src/types.ts';
import { ITEMS } from '../demo/src/madeUpItems.ts';
import { readOptions } from '../demo/src/options.ts';
import { startDemo } from './startDemo.ts';

const BACKEND = path.resolve(import.meta.dirname, '../../web/src/lib/backend.ts');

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
  const findWaiting = async (command: string) =>
    (await ask<RestoreReport>(command)).items.filter(({ obstacle }) => obstacle).map(({ id }) => id);
  assert.deepEqual(await findWaiting('open_copy'), ['screenshots']);
  assert.deepEqual(await findWaiting('check_copy_again'), ['screenshots']);
  await ask('install_programs', { ids: ['Valve.Steam'] });
  assert.deepEqual(await findWaiting('check_copy_again'), []);
});

test('the report leaves out what the settings skip', async () => {
  const { ask } = startDemo();
  const settings = await ask<object>('load_settings');
  await ask('save_settings', { settings: { ...settings, skippedFolders: ['D:\\', 'C:\\Recordings'] } });
  const { items, skipped } = await ask<ScanReport>('scan');
  assert.deepEqual(skipped, ['D:\\', 'C:\\Recordings']);
  assert.deepEqual(
    ITEMS.filter((item) => !items.includes(item)).map(({ id }) => id),
    ['recordings', 'photos'],
  );
});

test('a new Windows has in its report only what is there again', async () => {
  const { ask } = startDemo('after');
  const findIds = async () => (await ask<ScanReport>('scan')).items.map(({ id }) => id);
  assert.deepEqual(await findIds(), ['git-config', 'photos']);
  await ask('restore', { ids: ['ssh', 'wifi'], replaces: false });
  assert.deepEqual(await findIds(), ['ssh', 'wifi', 'git-config', 'photos']);
});

test('the address of the demo chooses its part', () => {
  assert.deepEqual(readOptions('?lang=ru&act=after&theme=dark'), { act: 'after', language: 'ru', theme: 'dark' });
  assert.deepEqual(readOptions('?act=other&theme=pink'), { act: 'before', language: null, theme: 'system' });
});
