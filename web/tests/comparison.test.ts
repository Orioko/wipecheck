import assert from 'node:assert/strict';
import { test } from 'node:test';
import { countItems, toCopy } from '../src/lib/comparison.ts';
import { joinCopies, NO_COPY } from '../src/lib/copy.ts';
import type { ComparedFolder, Comparison } from '../src/types.ts';
import { sampleItem } from './samples.ts';

const folder: ComparedFolder = {
  path: 'D:\\copy\\1',
  destination: 'D:\\copy',
  isEncrypted: false,
  hasGuide: true,
  hasProgram: true,
};
const comparison: Comparison = {
  createdAt: '2026-12-20T10:00:00',
  folder: 'D:\\copy',
  folders: [folder],
  saved: ['keys', 'firefox', 'photos'],
  links: [],
  damaged: [],
  changed: [{ id: 'notes', files: ['C:\\notes\\new.md'], fileCount: 1 }],
  isLocked: false,
};
const items = [
  sampleItem({ id: 'keys' }),
  sampleItem({ id: 'firefox', manualStep: { key: 'closeAppHint', args: { app: 'Firefox' } } }),
  sampleItem({ id: 'photos' }),
  sampleItem({ id: 'notes' }),
  sampleItem({ id: 'saves' }),
  sampleItem({ id: 'drive', canCopy: false }),
];

test('without an earlier copy nothing counts as saved', () => {
  assert.deepEqual(toCopy(null, items), NO_COPY);
});

test('files of an open program, changed files and damaged ones do not count as saved', () => {
  assert.deepEqual([...toCopy(comparison, items).saved], ['keys', 'photos']);
  assert.deepEqual([...toCopy({ ...comparison, damaged: ['photos'] }, items).saved], ['keys']);
});

test('every item that can be copied is counted once', () => {
  const { saved } = toCopy(comparison, items);
  assert.deepEqual(countItems(comparison, items, saved), { same: 2, changed: 2, damaged: 0, missing: 1 });
});

test('what is damaged in the copy is not called changed', () => {
  const checked = { ...comparison, damaged: ['photos'] };
  const { saved } = toCopy(checked, items);
  assert.deepEqual(countItems(checked, items, saved), { same: 1, changed: 2, damaged: 1, missing: 1 });
});

test('a new copy adds to the earlier one and names no folder twice', () => {
  const earlier = toCopy(comparison, items);
  const made = { saved: new Set(['notes']), folders: [folder, { ...folder, path: 'D:\\copy\\2' }], links: [] };
  const joined = joinCopies(earlier, made);
  assert.deepEqual([...joined.saved], ['keys', 'photos', 'notes']);
  assert.deepEqual(joined.folders.map(({ path }) => path), ['D:\\copy\\1', 'D:\\copy\\2']);
});
