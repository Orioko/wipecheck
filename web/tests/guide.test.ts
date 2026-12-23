import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LANGUAGES, LOCALES } from '../src/i18n/locales.ts';
import { createTranslator } from '../src/i18n/translator.ts';
import { composeGuide } from '../src/lib/guide.ts';
import type { BackupSummary } from '../src/types.ts';
import { sampleItem } from './samples.ts';

const summary: BackupSummary = {
  folder: 'D:\\copy',
  saved: ['keys'],
  failed: [],
  places: { keys: 'secrets\\SSH keys (1a2b3c)', notes: 'files\\50% & more #1 (4d5e6f)' },
  links: [],
  isEncrypted: false,
  hasProgram: false,
  cancelled: false,
};
const items = [
  sampleItem({ id: 'keys', category: 'secrets', sensitive: true, path: 'C:\\Users\\sam\\.ssh' }),
  sampleItem({ id: 'notes', title: { key: 'plain', args: { text: '<img src=x onerror=alert(1)>' } } }),
  sampleItem({ id: 'left', path: 'C:\\Users\\sam\\left' }),
];
const english = composeGuide({ items, byHand: [] }, summary, createTranslator('en'));

test('the page links to the folders next to it and names the old places', () => {
  assert.match(english, /href="\.\/secrets\/SSH%20keys%20\(1a2b3c\)\/"/);
  assert.match(english, /href="\.\/files\/50%25%20%26%20more%20%231%20\(4d5e6f\)\/"/);
  assert.ok(english.includes('C:\\Users\\sam\\.ssh'));
});

test('an item with missing files is marked, and one that was not copied is absent', () => {
  assert.equal(english.split('Not complete').length - 1, 1);
  assert.ok(!english.includes('sam\\left'));
});

test('a name of a file cannot add code to the page', () => {
  assert.ok(!english.includes('<img'));
  assert.ok(english.includes('&lt;img src=x'));
});

test('keys that are not encrypted get a warning only when there are any', () => {
  const [, notes] = items;
  assert.ok(english.includes('not encrypted'));
  assert.ok(!composeGuide({ items: [notes!], byHand: [] }, summary, createTranslator('en')).includes('not encrypted'));
});

test('a copy with a password explains how to open it and is not called open', () => {
  const page = composeGuide({ items, byHand: [] }, { ...summary, isEncrypted: true }, createTranslator('en'));
  assert.ok(page.includes('age -d -i wipecheck-key.age'));
  assert.ok(!page.includes('not encrypted'));
  assert.ok(page.includes('-o &quot;$HOME'), 'an opened file must not stay on the drive with the copy');
});

test('the page names the program only where it lies next to the copy', () => {
  const beside = composeGuide({ items, byHand: [] }, { ...summary, hasProgram: true }, createTranslator('en'));
  assert.ok(beside.includes('Wipecheck.exe'));
  assert.ok(!english.includes('Wipecheck.exe'));
});

test('settings of Windows itself have an explanation of their own', () => {
  const variables = sampleItem({ id: 'keys', category: 'settings', path: '' });
  const page = (item: typeof variables) => composeGuide({ items: [item], byHand: [] }, summary, createTranslator('en'));
  assert.ok(page(variables).includes('.reg'));
  assert.ok(!page({ ...variables, path: 'C:\\Users\\sam\\.gitconfig' }).includes('.reg'));
});

test('the page speaks every language', () => {
  for (const [language, isEncrypted] of LANGUAGES.flatMap((name) => [[name, false] as const, [name, true] as const])) {
    const page = composeGuide({ items, byHand: [] }, { ...summary, isEncrypted }, createTranslator(language));
    assert.ok(page.includes(`<html lang="${language}">`));
    assert.ok(page.includes(LOCALES[language].interface['guide.secrets']), language);
    assert.ok(!/\{\w+\}/.test(page.replace(/<style>.*<\/style>/s, '')), language);
  }
});

test('the page starts with what the copy cannot hold', () => {
  const drive = sampleItem({ id: 'drive', canCopy: false, title: { key: 'recoveryKey', args: { drive: 'D:' } } });
  const page = composeGuide({ items, byHand: [drive] }, summary, createTranslator('en'));
  const at = page.indexOf('Recovery key of drive D:');
  assert.ok(at > 0 && at < page.indexOf('SSH%20keys'));
  assert.ok(!page.includes('sam\\left'));
});
