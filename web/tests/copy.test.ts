import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addSummary, NO_COPY, withoutIncomplete } from '../src/lib/copy.ts';
import { listCopyTasks } from '../src/lib/copyTasks.ts';
import type { BackupSummary } from '../src/types.ts';
import { sampleDrive } from './samples.ts';

const summary = (changes: Partial<BackupSummary>): BackupSummary => ({
  folder: 'D:\\copy',
  saved: ['documents'],
  failed: [],
  links: [],
  cancelled: false,
  ...changes,
});
const inside = sampleDrive({ root: 'D:\\' });
const stick = sampleDrive({ root: 'F:\\', kind: 'removable', isPortable: true });
const TO = 'D:\\copy';
const link = { path: 'C:\\Users\\sam\\Documents\\photos', target: 'C:\\photos' };

test('files of an open program do not count as saved', () => {
  const result = withoutIncomplete(summary({ saved: ['documents', 'firefox'] }), new Set(['firefox']));
  assert.deepEqual([...addSummary(NO_COPY, result, TO).saved], ['documents']);
});

test('several attempts make one copy, and a folder without a complete item is no part of it', () => {
  const first = addSummary(NO_COPY, summary({}), TO);
  const failed = addSummary(first, summary({ folder: 'D:\\failed', saved: [] }), TO);
  const second = addSummary(failed, summary({ folder: 'D:\\second', saved: ['photos'] }), TO);
  assert.deepEqual([...second.saved], ['documents', 'photos']);
  assert.deepEqual(second.folders.map(({ path }) => path), ['D:\\copy', 'D:\\second']);
});

test('a copy on a disk inside the old PC has to be taken out', () => {
  const copy = addSummary(NO_COPY, summary({}), TO);
  const kinds = (scenario: 'reinstall' | 'newPc', destination = 'D:\\copy') =>
    listCopyTasks({ ...copy, folders: [{ path: 'any', destination }] }, [inside, stick], scenario).map(({ id }) => id);
  assert.deepEqual(kinds('newPc'), ['take D:']);
  assert.deepEqual(kinds('newPc', 'F:\\copy'), []);
  assert.deepEqual(kinds('reinstall'), []);
});

test('a link that was not followed becomes one task, also after a second attempt', () => {
  const copy = addSummary(addSummary(NO_COPY, summary({ links: [link] }), TO), summary({ links: [link] }), TO);
  const [task, ...others] = listCopyTasks(copy, [inside], 'reinstall');
  assert.equal(others.length, 0);
  assert.deepEqual([task?.kind, task?.links], ['links', [link]]);
});
