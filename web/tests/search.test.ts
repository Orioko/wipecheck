import assert from 'node:assert/strict';
import { test } from 'node:test';
import { explainPlace } from '../src/lib/placeNotes.ts';
import { sortIntoPlaces } from '../src/lib/places.ts';
import { findItems, findWords } from '../src/lib/search.ts';
import { listUnchecked } from '../src/lib/unchecked.ts';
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

test('accents and hyphens do not have to be written', () => {
  const names = [['Schlüssel'], ['contraseña'], ['Wi-Fi'], ['Учёба'], ['Cle\u0301s']];
  for (const [index, query] of ['schlussel', 'contrasena', 'wifi', 'учеба', 'clés'].entries()) {
    assert.deepEqual(findItems(names, query, texts), [names[index]]);
  }
});

test('the found words are marked where they stand in the text', () => {
  const cut = (text: string, query: string) => findWords(text, query).map(([start, end]) => text.slice(start, end));
  assert.deepEqual(cut('Wi-Fi of the café', 'wifi cafe'), ['Wi-Fi', 'café']);
  assert.deepEqual(cut('shop-api, SHOP', 'shop'), ['shop', 'SHOP']);
  assert.deepEqual(cut('🎮 Spiele', 'spiele'), ['Spiele']);
  assert.deepEqual(cut('anything', ' - '), []);
});

test('a folder that nobody has checked is found as not checked', () => {
  const report = { problems: [], skipped: ['D:\\work'] };
  assert.deepEqual(findItems(listUnchecked(report), 'work', ({ path }) => [path]), [{ path: 'D:\\work', message: null }]);
});

test('nothing is found before the user writes something', () => {
  assert.deepEqual(findItems(items, '  ', texts), []);
});

test('a drive on the disk with Windows is not called safe in the results', () => {
  const places = sortIntoPlaces([sampleItem({ id: 'a', path: 'G:\\photos' })], {
    scenario: 'reinstall',
    systemDrive: 'C:',
    notNeeded: {},
  });
  const report = { besideWindows: [{ drive: 'G:', totalBytes: 1 }], unknownDisks: [] };
  assert.deepEqual(explainPlace('stays', places, report), { note: 'placeNote.staysBeside', isRisky: true });
  assert.deepEqual(explainPlace('stays', places, { ...report, besideWindows: [] }), { note: 'placeNote.stays', isRisky: false });
});
