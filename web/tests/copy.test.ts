import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addSummary, findSecrecy, NO_COPY, withoutIncomplete } from '../src/lib/copy.ts';
import { listCopyTasks } from '../src/lib/copyTasks.ts';
import type { BackupSummary } from '../src/types.ts';
import { sampleDrive } from './samples.ts';

const summary = (changes: Partial<BackupSummary>): BackupSummary => ({
  folder: 'D:\\copy',
  saved: ['documents'],
  failed: [],
  places: { documents: 'files\\Documents' },
  links: [],
  isEncrypted: false,
  hasProgram: false,
  cancelled: false,
  ...changes,
});
const inside = sampleDrive({ root: 'D:\\' });
const stick = sampleDrive({ root: 'F:\\', kind: 'removable', isPortable: true });
const TO = 'D:\\copy';
const link = { path: 'C:\\Users\\sam\\Documents\\photos', target: 'C:\\photos' };

test('files of an open program do not count as saved', () => {
  const result = withoutIncomplete(summary({ saved: ['documents', 'firefox'] }), new Set(['firefox']));
  assert.deepEqual([...addSummary(NO_COPY, result, TO, true).saved], ['documents']);
});

test('a copy with one open folder is not called encrypted', () => {
  const locked = addSummary(NO_COPY, summary({ isEncrypted: true }), TO, true);
  assert.equal(findSecrecy(NO_COPY.folders), 'open');
  assert.equal(findSecrecy(locked.folders), 'encrypted');
  assert.equal(findSecrecy(addSummary(locked, summary({ folder: 'D:\\second' }), TO, true).folders), 'partly');
});

test('several attempts make one copy, also when one of them saved no item completely', () => {
  const first = addSummary(NO_COPY, summary({}), TO, true);
  const failed = addSummary(first, summary({ folder: 'D:\\failed', saved: [] }), TO, true);
  const empty = addSummary(failed, summary({ folder: 'D:\\empty', saved: [], places: {} }), TO, false);
  const second = addSummary(empty, summary({ folder: 'D:\\second', saved: ['photos'] }), TO, true);
  assert.deepEqual([...second.saved], ['documents', 'photos']);
  assert.deepEqual(second.folders.map(({ path }) => path), ['D:\\copy', 'D:\\failed', 'D:\\second']);
});

test('a copy on a disk inside the old PC has to be taken out', () => {
  const copy = addSummary(NO_COPY, summary({}), TO, true);
  const kinds = (scenario: 'reinstall' | 'newPc', destination = 'D:\\copy') =>
    listCopyTasks({ ...copy, folders: [{ path: 'any', destination, hasGuide: true, isEncrypted: false, hasProgram: true }] }, [inside, stick], scenario).map(({ id }) => id);
  assert.deepEqual(kinds('newPc'), ['take D: any']);
  assert.deepEqual(kinds('newPc', 'F:\\copy'), []);
  assert.deepEqual(kinds('reinstall'), []);
});

test('a link that was not followed becomes one task, also after a second attempt', () => {
  const copy = addSummary(addSummary(NO_COPY, summary({ links: [link] }), TO, true), summary({ links: [link] }), TO, true);
  const [task, ...others] = listCopyTasks(copy, [inside], 'reinstall');
  assert.equal(others.length, 0);
  assert.deepEqual([task?.kind, task?.links], ['links', [link]]);
});

test('a drive that was taken out has to be taken again after another copy on it', () => {
  const first = addSummary(NO_COPY, summary({}), TO, true);
  const second = addSummary(first, summary({ folder: 'D:\\second' }), TO, true);
  const [before] = listCopyTasks(first, [inside], 'newPc');
  const [after, ...others] = listCopyTasks(second, [inside], 'newPc');
  assert.equal(others.length, 0);
  assert.notEqual(before?.id, after?.id);
  assert.deepEqual(after?.folders, ['D:\\copy', 'D:\\second']);
});
