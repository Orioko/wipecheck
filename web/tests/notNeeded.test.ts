import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isNotNeeded, leaveOut, takeBack } from '../src/lib/notNeeded.ts';
import { sortIntoPlaces, type Scenario } from '../src/lib/places.ts';
import { DEFAULT_SETTINGS, isDefault, toDefault } from '../src/settings/settings.ts';
import type { ReportItem } from '../src/types.ts';
import { sampleItem } from './samples.ts';

const MB = 1024 ** 2;
const files = (count: number, sizeBytes: number) =>
  sampleItem({ id: 'downloads', reason: { key: 'files', args: { count } }, sizeBytes });
const unknown = (id: string, sizeBytes: number | null) =>
  sampleItem({ id, fate: 'unknown', reason: { key: 'unknownAppData' }, sizeBytes });

const sort = (items: ReportItem[], notNeeded = {}, scenario: Scenario = 'reinstall') =>
  sortIntoPlaces(items, { scenario, systemDrive: 'C:', notNeeded });
const idsOf = (items: ReportItem[]) => items.map(({ id }) => id);

test('what the user does not need is neither lost nor safe', () => {
  const [item, other] = [files(100, 50 * MB), sampleItem({ id: 'other' })];
  const places = sort([item, other], leaveOut({}, [item]));
  assert.deepEqual(idsOf(places.notNeeded), ['downloads']);
  assert.deepEqual(idsOf(places.lost), ['other']);
  assert.deepEqual([places.cloud, places.redownload, places.stays].flat(), []);
});

test('it comes back when something new is in it', () => {
  const decided = leaveOut({}, [files(100, 50 * MB)]);
  const stays = [files(100, 50 * MB), files(100, 55 * MB), files(3, MB)];
  const newer = { ...files(100, 50 * MB), changedAt: '2026-12-20T10:00:00' };
  const returns = [files(101, 50 * MB), files(100, 80 * MB), newer, { ...files(100, 50 * MB), id: 'elsewhere' }];
  assert.deepEqual(stays.map((item) => isNotNeeded(item, decided)), [true, true, true]);
  assert.deepEqual(returns.map((item) => isNotNeeded(item, decided)), [false, false, false, false]);
});

test('it comes back for another reason, also when that is a part of the text', () => {
  const project = (...parts: { key: 'unpushedCommits' | 'uncommittedFiles'; count: number }[]) =>
    sampleItem({
      id: 'shop',
      category: 'code',
      reason: { key: 'list', args: { parts: parts.map(({ key, count }) => ({ key, args: { count } })) } },
    });
  const decided = leaveOut({}, [project({ key: 'uncommittedFiles', count: 2 })]);
  assert.ok(isNotNeeded(project({ key: 'uncommittedFiles', count: 2 }), decided));
  assert.ok(!isNotNeeded(project({ key: 'uncommittedFiles', count: 3 }), decided));
  assert.ok(!isNotNeeded(project({ key: 'unpushedCommits', count: 1 }, { key: 'uncommittedFiles', count: 1 }), decided));

  const both = (commits: number) => project({ key: 'unpushedCommits', count: commits }, { key: 'uncommittedFiles', count: 400 });
  assert.ok(!isNotNeeded(both(2), leaveOut({}, [both(1)])));
});

test('another file that waits for the upload is not covered by an old decision', () => {
  const waiting = (changedAt: string) =>
    sampleItem({ id: 'new', reason: { key: 'waitingUploads', args: { count: 1, cloud: 'OneDrive' } }, changedAt });
  const decided = leaveOut({}, [waiting('2026-12-01T10:00:00')]);
  assert.ok(isNotNeeded(waiting('2026-12-01T10:00:00'), decided));
  assert.ok(!isNotNeeded(waiting('2026-12-20T10:00:00'), decided));
});

test('a cache of an unknown program may grow, but not without an end', () => {
  const decided = leaveOut({}, [unknown('app', 100 * MB)]);
  assert.ok(isNotNeeded({ ...unknown('app', 200 * MB), changedAt: '2026-12-20T10:00:00' }, decided));
  assert.ok(!isNotNeeded(unknown('app', 5000 * MB), decided));
});

test('names stay out of the settings', () => {
  const item = sampleItem({ id: 'a1', path: 'C:\\Users\\sam', reason: { key: 'inCloud', args: { cloud: 'Dropbox', what: { key: 'files', args: { count: 3 } } } } });
  assert.deepEqual(leaveOut({}, [item]), { a1: { reason: 'inCloud files', counts: [3], bytes: 10, changedAt: null } });
});

test('the decision can be taken back', () => {
  const [one, two] = [sampleItem({ id: 'one' }), sampleItem({ id: 'two' })];
  assert.deepEqual(Object.keys(takeBack(leaveOut({}, [one, two]), [one])), ['two']);
});

test('small data of unknown programs does not wait for a decision', () => {
  const places = sort([unknown('small', 10 * MB), unknown('large', 11 * MB), unknown('odd', null)]);
  assert.deepEqual(idsOf(places.small), ['small']);
  assert.deepEqual(idsOf(places.unknown).sort(), ['large', 'odd']);
});

test('settings are counted in the detail', () => {
  const variables = (count: number) =>
    sampleItem({ id: 'v', reason: { key: 'holdsVariables' }, detail: { key: 'settingEntries', args: { count } }, sizeBytes: null });
  const decided = leaveOut({}, [variables(4)]);
  assert.deepEqual([4, 3, 5].map((count) => isNotNeeded(variables(count), decided)), [true, true, false]);
});

test('another copy or drive counts more than the decision', () => {
  const moved = sampleItem({ id: 'moved', path: 'E:\\films' });
  const decided = leaveOut({}, [moved]);
  assert.deepEqual(idsOf(sort([moved], decided).stays), ['moved']);
  assert.deepEqual(idsOf(sort([moved], decided, 'newPc').notNeeded), ['moved']);
});

test('a reset of the settings keeps the decisions', () => {
  const settings = { ...DEFAULT_SETTINGS, hideNames: true, notNeeded: leaveOut({}, [files(1, 1)]) };
  assert.ok(!isDefault(settings));
  assert.ok(isDefault(toDefault(settings)));
  assert.deepEqual(toDefault(settings).notNeeded, settings.notNeeded);
});
