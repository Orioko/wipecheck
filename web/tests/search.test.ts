import assert from 'node:assert/strict';
import { test } from 'node:test';
import { explainPlace } from '../src/lib/placeNotes.ts';
import { sortIntoPlaces } from '../src/lib/places.ts';
import { findItems } from '../src/lib/search.ts';
import { sampleItem } from './samples.ts';

const texts = (words: string[]) => words;
const items = [
  ['shop-api', 'C:\\Users\\sam\\projects\\shop-api'],
  ['Дипломная работа', 'D:\\Учёба'],
  ['Straße', 'C:\\Fotos'],
];

test('finds a part of the name or of the path in any case', () => {
  assert.deepEqual(findItems(items, 'SHOP', texts), [items[0]]);
  assert.deepEqual(findItems(items, 'users\\sam', texts), [items[0]]);
  assert.deepEqual(findItems(items, 'диплом', texts), [items[1]]);
});

test('every word has to fit, in any order', () => {
  assert.deepEqual(findItems(items, 'api  sam', texts), [items[0]]);
  assert.deepEqual(findItems(items, 'api fotos', texts), []);
});

test('nothing is found before the user writes something', () => {
  assert.deepEqual(findItems(items, '  ', texts), []);
});

test('a drive on the disk with Windows is not called safe in the results', () => {
  const places = sortIntoPlaces([sampleItem({ id: 'a', path: 'G:\\photos' })], 'reinstall', 'C:');
  const report = { besideWindows: [{ drive: 'G:', totalBytes: 1 }], unknownDisks: [] };
  assert.deepEqual(explainPlace('stays', places, report), { note: 'placeNote.staysBeside', isRisky: true });
  assert.deepEqual(explainPlace('stays', places, { ...report, besideWindows: [] }), { note: 'placeNote.stays', isRisky: false });
});
