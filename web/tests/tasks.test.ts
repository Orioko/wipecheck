import assert from 'node:assert/strict';
import { test } from 'node:test';
import { findDiskRisk, sortIntoPlaces, type Scenario } from '../src/lib/places.ts';
import { measureProgress } from '../src/lib/reportProgress.ts';
import { isRecheckedByScan, listPartitionTasks, listTasks, openItems } from '../src/lib/tasks.ts';
import type { ReportItem } from '../src/types.ts';
import { sampleItem } from './samples.ts';

const placesOf = (items: ReportItem[], scenario: Scenario = 'reinstall') =>
  sortIntoPlaces(items, { scenario, systemDrive: 'C:', notNeeded: {} });
const NONE = new Set<string>();

const documents = sampleItem({ id: 'documents' });
const byHand = sampleItem({ id: 'disk', canCopy: false });
const inCloud = (id: string, cloud: string) =>
  sampleItem({ id, fate: 'cloud', reason: { key: 'inCloud', args: { cloud, what: { key: 'desktop' } } } });
const untrusted = (id: string) => sampleItem({ id, category: 'code', manualStep: { key: 'trustRepoHint' } });

test('findings that a copy solves need no task', () => {
  assert.deepEqual(listTasks(placesOf([documents])), []);
});

test('whatever is lost and cannot be copied becomes a task', () => {
  assert.deepEqual(listTasks(placesOf([byHand])).map(({ id, kind }) => [id, kind]), [['byHand disk', 'byHand']]);
});

test('every browser has its own task, and every cloud has one for all its folders', () => {
  const browsers = ['one', 'two'].map((id) =>
    sampleItem({ id, category: 'browsers', manualStep: { key: 'exportPasswordsHint' } }),
  );
  const tasks = listTasks(placesOf([inCloud('a', 'OneDrive'), inCloud('b', 'OneDrive'), inCloud('c', 'Dropbox'), ...browsers]));
  assert.deepEqual(
    tasks.map(({ kind, items }) => [kind, items.length]),
    [
      ['passwords', 1],
      ['passwords', 1],
      ['cloud', 2],
      ['cloud', 1],
    ],
  );
});

test('a cloud task says what Windows knows about the uploads', () => {
  const root = (key: 'cloudFolder' | 'uploadsDone', cloud: string) =>
    sampleItem({ id: `${cloud} ${key}`, fate: 'cloud', reason: { key, args: { cloud } } });
  const waiting = sampleItem({ id: 'new', reason: { key: 'waitingUploads', args: { count: 5, cloud: 'OneDrive' } } });
  const uploadsOf = (...items: ReportItem[]) =>
    listTasks(placesOf(items)).map(({ uploads }) => uploads && [uploads.key, uploads.count]);
  const onOtherDrive = (item: ReportItem) => ({ ...item, id: `other ${item.id}`, path: 'E:\\OneDrive' });

  assert.deepEqual(uploadsOf(root('cloudFolder', 'OneDrive'), waiting), [['task.cloud.waiting', 5]]);
  assert.deepEqual(uploadsOf(root('uploadsDone', 'OneDrive'), inCloud('a', 'OneDrive')), [['task.cloud.looksDone', 0]]);
  assert.deepEqual(uploadsOf(root('cloudFolder', 'Dropbox'), waiting), [null]);
  assert.deepEqual(uploadsOf(inCloud('a', 'Dropbox')), [null]);
  assert.deepEqual(
    uploadsOf(root('uploadsDone', 'OneDrive'), onOtherDrive(root('cloudFolder', 'OneDrive')), onOtherDrive(waiting)),
    [null],
  );
});

test('the folder of a cloud is no drive that a reinstall leaves alone', () => {
  const reason = { key: 'cloudFolder', args: { cloud: 'Google Drive' } } as const;
  const places = placesOf([sampleItem({ id: 'g', path: 'G:\\', fate: 'cloud', reason })]);
  assert.deepEqual(places.stays, []);
  assert.deepEqual(listTasks(places).map(({ kind }) => kind), ['cloud']);
});

test('small data of unknown programs has to be in the copy too', () => {
  const small = sampleItem({ id: 'small', fate: 'unknown', reason: { key: 'unknownAppData' } });
  const places = placesOf([documents, small]);
  assert.equal(measureProgress(places, [], new Set(['documents']), NONE).copy, 'partial');
  assert.equal(measureProgress(places, [], new Set(['documents', 'small']), NONE).copy, 'done');
});

test('a cloud that was fine is a new task when files start to wait', () => {
  const root = sampleItem({ id: 'root', fate: 'cloud', reason: { key: 'cloudFolder', args: { cloud: 'OneDrive' } } });
  const waiting = (count: number, changedAt: string | null = null) =>
    sampleItem({ id: 'new', reason: { key: 'waitingUploads', args: { count, cloud: 'OneDrive' } }, changedAt });
  const states = [[], [waiting(1)], [waiting(2)], [waiting(2, '2026-12-20T10:00:00')]];
  const ids = states.map((items) => listTasks(placesOf([root, ...items]))[0]?.id);
  assert.equal(new Set(ids).size, 4);
});

test('repositories of another account are one question', () => {
  const [task, ...others] = listTasks(placesOf([untrusted('a'), untrusted('b')]));
  assert.equal(others.length, 0);
  assert.deepEqual(task?.items.map(({ id }) => id), ['a', 'b']);
});

test('the key of an encrypted drive is lost in both plans, although the drive stays', () => {
  const key = sampleItem({
    id: 'key',
    category: 'secrets',
    path: '',
    canCopy: false,
    manualStep: { key: 'recoveryKeyHint', args: { name: 'D:' } },
  });
  for (const plan of ['reinstall', 'newPc'] as const) {
    const places = placesOf([key], plan);
    assert.deepEqual(places.lost, [key]);
    assert.deepEqual(listTasks(places).map(({ kind, name }) => [kind, name?.args?.text]), [['recoveryKey', 'D:']]);
  }
});

test('what stays on another drive needs no work', () => {
  assert.deepEqual(listTasks(placesOf([{ ...byHand, path: 'D:\\disk' }])), []);
});

test('nothing is finished while a single item is in no copy', () => {
  const photos = sampleItem({ id: 'photos' });
  const places = placesOf([documents, photos]);
  const measure = (saved: string[]) => measureProgress(places, [], new Set(saved), NONE);
  assert.deepEqual([measure([]).copy, measure([]).done], ['todo', 0]);
  assert.deepEqual([measure(['photos']).copy, measure(['photos']).done], ['partial', 0]);
  assert.deepEqual(measure(['photos']).unsaved, [documents]);
  assert.deepEqual([measure(['photos', 'documents']).copy, measure(['photos', 'documents']).done], ['done', 1]);
});

test('a task that was done opens again when a scan adds something to it', () => {
  const [before] = listTasks(placesOf([inCloud('a', 'OneDrive')]));
  const [same] = listTasks(placesOf([{ ...inCloud('a', 'OneDrive'), sizeBytes: 99 }]));
  const [after] = listTasks(placesOf([inCloud('a', 'OneDrive'), inCloud('b', 'OneDrive')]));
  assert.equal(before?.id, same?.id);
  assert.notEqual(before?.id, after?.id);
});

test('a program that was closed is checked again by the next scan', () => {
  const mail = sampleItem({ id: 'mail', manualStep: { key: 'closeAppHint', args: { app: 'Thunderbird' } } });
  const [close] = listTasks(placesOf([mail]));
  assert.ok(isRecheckedByScan(close!.id));
  assert.ok(!isRecheckedByScan('passwords mail'));
});

test('a browser is saved only partly until its passwords are exported', () => {
  const chrome = sampleItem({ id: 'chrome', category: 'browsers', manualStep: { key: 'exportPasswordsHint' } });
  const tasks = listTasks(placesOf([chrome, documents]));
  assert.deepEqual([...openItems(tasks, 'passwords', NONE)], ['chrome']);
  assert.deepEqual([...openItems(tasks, 'passwords', new Set([tasks[0]!.id]))], []);
});

test('the name of a browser profile can be hidden, the name of a program is no secret', () => {
  const title = { key: 'plain', args: { text: 'Chrome (Sam)' } } as const;
  const chrome = sampleItem({ id: 'chrome', title, titleIsPrivate: true, manualStep: { key: 'checkSyncHint' } });
  const mail = sampleItem({ id: 'mail', titleIsPrivate: true, manualStep: { key: 'closeAppHint', args: { app: 'Mail' } } });
  const tasks = listTasks(placesOf([chrome, mail]));
  assert.deepEqual(tasks.map(({ kind, isNamePrivate }) => [kind, isNamePrivate]), [
    ['close', false],
    ['sync', true],
  ]);
});

test('work that the copy depends on is a part of its own', () => {
  const mail = sampleItem({ id: 'mail', manualStep: { key: 'closeAppHint', args: { app: 'Thunderbird' } } });
  const places = placesOf([mail, byHand]);
  const { parts } = measureProgress(places, listTasks(places), new Set(['mail']), NONE);
  assert.deepEqual(parts.map(({ id, left }) => [id, left]), [
    ['before', 1],
    ['copy', 0],
    ['after', 1],
  ]);
});

test('a saved copy does not finish the tasks', () => {
  const places = placesOf([documents, byHand]);
  const tasks = listTasks(places);
  const saved = new Set(['documents']);
  assert.deepEqual([measureProgress(places, tasks, saved, NONE).done, measureProgress(places, tasks, saved, NONE).total], [1, 2]);
  assert.equal(measureProgress(places, tasks, saved, new Set(['byHand disk'])).done, 2);
});

test('drives that may be wiped with Windows are not called safe', () => {
  const stays = [sampleItem({ path: 'g:\\photos' }), sampleItem({ path: 'V:\\music' })];
  const beside = { besideWindows: [{ drive: 'G:', totalBytes: 1 }], unknownDisks: ['V:'] };
  assert.equal(findDiskRisk(stays, beside), 'placeNote.staysBeside');
  assert.equal(findDiskRisk(stays.slice(1), beside), 'placeNote.staysUnknown');
  assert.equal(findDiskRisk(stays, { besideWindows: [], unknownDisks: [] }), null);
});

test('drives on the disk of Windows get a warning only when Windows is installed again', () => {
  const report = {
    createdAt: '', durationMs: 0, systemDrive: 'C:', besideWindows: [{ drive: 'G:', totalBytes: 50 }, { drive: 'H:', totalBytes: null }], unknownDisks: [], windowsBytes: 100, items: [], problems: [], skipped: [], comparison: null,
  };
  const [task, ...others] = listPartitionTasks(report, 'reinstall');
  assert.equal(others.length, 0);
  assert.deepEqual(task?.partitions?.map(({ name, isWindows }) => [name, isWindows]), [['Windows (C:)', true], ['G:', false], ['H:', false]]);
  assert.deepEqual(listPartitionTasks(report, 'newPc'), []);
  assert.deepEqual(listPartitionTasks({ ...report, besideWindows: [] }, 'reinstall'), []);
});
