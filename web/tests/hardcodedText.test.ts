import assert from 'node:assert/strict';
import path from 'node:path';
import { test } from 'node:test';
import { findHardcodedTexts, findTexts } from './findTexts.ts';

test('components take every text from the locales', () => {
  const { fileCount, found } = findHardcodedTexts(path.resolve(import.meta.dirname, '../src'));
  assert.ok(fileCount > 10);
  assert.deepEqual(found, {}, 'move the text to locales/*.json');
});

test('the search for texts notices the usual places', () => {
  assert.deepEqual(findTexts('<button title="Open it">\n  Save a copy\n</button>'), ['Save a copy', 'Open it']);
  assert.deepEqual(findTexts('onOpen: () => Promise<void>'), []);
  assert.deepEqual(findTexts("<b className=\"tag\">{t('item.private')}</b>"), []);
});
