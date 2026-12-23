import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addResults, canPutBack, countLacking, forgetChanged, keepFiles, stateOf } from '../src/lib/restore.ts';
import { describeRestore } from '../src/lib/restoreProgress.ts';
import type { RestoreItem, RestoreReport, RestoreSummary } from '../src/types.ts';

const sample = (changes: Partial<RestoreItem> = {}): RestoreItem => ({
  id: 'notes',
  category: 'notes',
  title: { key: 'plain', args: { text: 'Notes' } },
  titleIsPrivate: true,
  sensitive: false,
  sizeBytes: 10,
  oldPath: 'C:\\Users\\old\\Notes',
  path: 'C:\\Users\\new\\Notes',
  copiedAt: '2026-12-20T10:00:00',
  isSetting: false,
  obstacle: null,
  openApp: null,
  isComplete: true,
  isEncrypted: false,
  olderFiles: 0,
  ...changes,
});
const summary = (changes: Partial<RestoreSummary> = {}): RestoreSummary => ({
  returned: [],
  different: [],
  failed: [],
  replaced: [],
  cancelled: false,
  ...changes,
});
const sampleReport = (items: RestoreItem[], changes: Partial<RestoreReport> = {}): RestoreReport => ({
  copy: {
    id: 'copy',
    folder: 'E:\\',
    pcName: '',
    createdAt: '2026-12-20T10:00:00',
    itemCount: items.length,
    isFromOtherWindows: true,
    password: 'nothing',
  },
  items,
  drives: [],
  absent: [],
  replaced: [],
  hasProgramList: false,
  programs: null,
  hasChecksums: true,
  lockedCopies: 0,
  ...changes,
});
const finished = { status: 'finished' } as const;
const item = sample();
const nothing = new Map();
const different = { id: 'notes', files: ['C:\\Users\\new\\Notes\\a.md'], fileCount: 1 };
const failure = { ...different, isFinal: false, title: item.title, message: { key: 'plain', args: { text: 'in use' } } } as const;

test('an item is returned only when the attempt says so', () => {
  assert.equal(stateOf(item, nothing), 'ready');
  assert.equal(stateOf(item, addResults(nothing, summary({ cancelled: true }))), 'ready');
  assert.equal(stateOf(item, addResults(nothing, summary({ different: [different] }))), 'attention');
  assert.equal(stateOf(item, addResults(nothing, summary({ failed: [failure] }))), 'attention');
  assert.equal(stateOf(item, addResults(nothing, summary({ returned: ['notes'] }))), 'returned');
});

test('an item that is not complete in the copy is never completely returned', () => {
  const results = addResults(nothing, summary({ returned: ['notes'] }));
  assert.equal(stateOf(sample({ isComplete: false }), results), 'partly');
});

test('an item with files that are damaged in the copy is over, but not returned', () => {
  const results = addResults(nothing, summary({ failed: [{ ...failure, isFinal: true }] }));
  assert.equal(stateOf(item, results), 'partly');
  assert.ok(!canPutBack(item, results));
  const report = sampleReport([item]);
  assert.equal(countLacking(report, results), 1);
  assert.equal(describeRestore({ report, results, unticked: new Set(), run: finished }).stage, 'emptied');
});

test('files of the user stay a question until the user answers it', () => {
  const asked = addResults(nothing, summary({ different: [different] }));
  assert.ok(!canPutBack(item, asked));
  assert.equal(stateOf(item, keepFiles(asked, 'notes')), 'kept');
  assert.equal(stateOf(item, addResults(asked, summary({ returned: ['notes'] }))), 'returned');
});

test('a failed item can be tried again, a blocked one cannot', () => {
  assert.ok(canPutBack(item, addResults(nothing, summary({ failed: [failure] }))));
  assert.ok(!canPutBack(sample({ obstacle: { key: 'placeUnknown' } }), nothing));
});

test('a failure is not hidden by the answer about other files', () => {
  const results = addResults(nothing, summary({ different: [different], failed: [failure] }));
  assert.equal(stateOf(item, keepFiles(results, 'notes')), 'attention');
});

test('a new folder for a drive makes its items wait again', () => {
  const other = sample({ id: 'other' });
  const results = addResults(nothing, summary({ returned: ['notes', 'other'] }));
  const known = forgetChanged(results, [item, other], [sample({ path: 'E:\\Notes' }), other]);
  assert.equal(stateOf(item, known), 'ready');
  assert.equal(stateOf(other, known), 'returned');
});

test('an item is not called returned when a copy that was unlocked later has a newer version', () => {
  const results = addResults(nothing, summary({ returned: ['notes'] }));
  const newer = sample({ copiedAt: '2027-01-01T10:00:00' });
  assert.equal(stateOf(newer, forgetChanged(results, [item], [newer])), 'ready');
  const filled = sample({ olderFiles: 1 });
  assert.equal(stateOf(filled, forgetChanged(results, [item], [filled])), 'ready');
});

test('everything that the copy lacks is counted', () => {
  assert.equal(countLacking(sampleReport([item, sample({ isComplete: false })], { absent: [item.title] }), nothing), 2);
});

test('the return is called complete only when nothing at all is left', () => {
  const other = sample({ id: 'other' });
  const report = sampleReport([item, other]);
  const describe = (returned: string[], unticked: string[] = [], known = report) =>
    describeRestore({
      report: known,
      results: addResults(nothing, summary({ returned })),
      unticked: new Set(unticked),
      run: finished,
    }).stage;
  assert.equal(describe(['notes', 'other']), 'complete');
  assert.equal(describe(['notes']), 'stopped');
  assert.equal(describe(['notes'], ['other']), 'ticked');
  assert.equal(describe(['notes', 'other'], [], { ...report, lockedCopies: 1 }), 'ticked');
  assert.equal(describe(['notes', 'other'], [], { ...report, absent: [item.title] }), 'emptied');
  assert.equal(describe(['notes', 'other'], [], sampleReport([item, sample({ id: 'other', isComplete: false })])), 'emptied');
  assert.equal(describe(['notes'], [], sampleReport([item, sample({ id: 'other', obstacle: { key: 'driveNotOpen' } })])), 'waiting');
});

test('an item with an obstacle stays in sight even without a tick', () => {
  const blocked = sample({ id: 'other', obstacle: { key: 'driveNotOpen' } });
  const progress = describeRestore({
    report: sampleReport([item, blocked]),
    results: addResults(nothing, summary({ returned: ['notes'] })),
    unticked: new Set(['other']),
    run: finished,
  });
  assert.deepEqual([progress.stage, progress.done, progress.total], ['waiting', 1, 2]);
});

test('files that the user has kept are not called returned', () => {
  const other = sample({ id: 'other' });
  const answered = keepFiles(addResults(nothing, summary({ returned: ['other'], different: [different] })), 'notes');
  const report = sampleReport([item, other]);
  const { stage, kept } = describeRestore({ report, results: answered, unticked: new Set(), run: finished });
  assert.deepEqual([stage, kept], ['settled', 1]);
});
