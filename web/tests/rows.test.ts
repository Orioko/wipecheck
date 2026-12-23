import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cardStateOf, leftByHand, type RowContext } from '../src/components/losses/rows.ts';
import { sampleItem } from './samples.ts';

const keys = sampleItem({ id: 'keys', category: 'secrets' });
const drive = sampleItem({ id: 'drive', category: 'secrets', canCopy: false });

const rowsWith = (changes: Partial<RowContext>): RowContext => ({
  selection: { ids: new Set(), toggle: () => {} },
  notNeeded: {
    open: new Set(),
    decided: new Set(),
    leaveOut: () => {},
    takeBack: () => {},
    latest: [],
    forgetLatest: () => {},
  },
  saved: new Set(),
  partlySaved: new Set(),
  changed: new Map(),
  damaged: new Set(),
  savedByHand: new Set(),
  isBusy: false,
  areNamesHidden: false,
  ...changes,
});

test('a card is not ready while something in it exists only on this PC', () => {
  assert.equal(cardStateOf([keys], rowsWith({})), 'no');
  assert.equal(cardStateOf([keys, drive], rowsWith({ savedByHand: new Set(['drive']) })), 'no');
  assert.equal(cardStateOf([drive], rowsWith({})), 'no');
});

test('what the copy cannot hold is still left to do after the copy', () => {
  const rows = rowsWith({ saved: new Set(['keys']) });
  assert.equal(cardStateOf([keys, drive], rows), 'partly');
  assert.equal(leftByHand([keys, drive], rows), 1);
});

test('a card is ready when the rest was saved by hand', () => {
  const rows = rowsWith({ saved: new Set(['keys']), savedByHand: new Set(['drive']) });
  assert.equal(cardStateOf([keys, drive], rows), 'yes');
  assert.equal(leftByHand([keys, drive], rows), 0);
});

test('a browser without its exported passwords is copied only partly', () => {
  assert.equal(cardStateOf([keys], rowsWith({ saved: new Set(['keys']), partlySaved: new Set(['keys']) })), 'partly');
});
