import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createTranslator } from '../src/i18n/translator.ts';
import { describeLosses } from '../src/lib/verdict.ts';
import { sampleItem } from './samples.ts';

const english = createTranslator('en');

test('keys, projects and the size are named', () => {
  const lost = [
    sampleItem({ id: 'key', category: 'secrets' }),
    sampleItem({ id: 'one', category: 'code', path: 'C:\\one', sizeBytes: 2000 }),
    sampleItem({ id: 'ignored', category: 'code', path: 'C:\\one', sizeBytes: 20 }),
  ];
  assert.equal(describeLosses(lost, english).replaceAll('\u00a0', ' '), '1 access key, 1 code project, and 2.0 KB of data');
});

test('a loss of unknown size is counted instead of being called 0 B', () => {
  const browser = sampleItem({ category: 'browsers', sizeBytes: null, canCopy: false });
  assert.equal(describeLosses([browser], english).replaceAll('\u00a0', ' '), '1 item');
});
