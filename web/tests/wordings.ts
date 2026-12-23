import assert from 'node:assert/strict';
import type { Language, Wording } from '../src/i18n/locales.ts';

type Wordings = Record<string, Wording>;

const COUNTS = [...Array.from({ length: 121 }, (_, count) => count), 1000, 1_000_000];

const formsOf = (wording: Wording) => (typeof wording === 'string' ? [wording] : Object.values(wording));
const placeholdersOf = (wording: Wording) =>
  [...new Set(formsOf(wording).flatMap((form) => form.match(/\{\w+\}/g) ?? []))].sort();

export function checkTranslation(translated: Wordings, english: Wordings): void {
  assert.deepEqual(Object.keys(translated).sort(), Object.keys(english).sort());
  for (const key of Object.keys(english)) {
    assert.deepEqual(placeholdersOf(translated[key]!), placeholdersOf(english[key]!), key);
    assert.ok(formsOf(translated[key]!).every((form) => form.trim() !== ''), key);
  }
}

export function checkPlurals(wordings: Wordings, language: Language): void {
  const plurals = new Intl.PluralRules(language);
  for (const [key, wording] of Object.entries(wordings)) {
    if (typeof wording === 'string') continue;
    for (const count of COUNTS) {
      const form: string | undefined = wording[plurals.select(count)] ?? wording.other;
      assert.ok(form, `${key} has no form for ${count}`);
      assert.ok(count <= 1 || form.includes('{count}'), `${key} hides the count ${count}`);
    }
  }
}
