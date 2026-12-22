import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LANGUAGES, LOCALES, type Locale, type Wording } from '../src/i18n/locales.ts';

const COUNTS = [...Array.from({ length: 121 }, (_, count) => count), 1000, 1_000_000];
const SECTIONS = ['interface', 'messages'] as const;

const formsOf = (wording: Wording) => (typeof wording === 'string' ? [wording] : Object.values(wording));
const placeholdersOf = (text: string) => new Set(text.match(/\{\w+\}/g));
const allPlaceholders = (wording: Wording) => [...new Set(formsOf(wording).flatMap((form) => [...placeholdersOf(form)]))].sort();

for (const language of LANGUAGES) {
  const locale: Locale = LOCALES[language];
  const plurals = new Intl.PluralRules(language);

  test(`${language} has the same texts and placeholders as English`, () => {
    for (const section of SECTIONS) {
      const translated: Record<string, Wording> = locale[section];
      const english: Record<string, Wording> = LOCALES.en[section];
      assert.deepEqual(Object.keys(translated).sort(), Object.keys(english).sort());
      for (const key of Object.keys(english)) {
        assert.deepEqual(allPlaceholders(translated[key]!), allPlaceholders(english[key]!), key);
        assert.ok(formsOf(translated[key]!).every((form) => form.trim() !== ''), key);
      }
    }
    assert.equal(locale.units.length, LOCALES.en.units.length);
  });

  test(`${language} has a form for every count and never drops the number`, () => {
    for (const section of SECTIONS) {
      for (const [key, wording] of Object.entries<Wording>(locale[section])) {
        if (typeof wording === 'string') continue;
        for (const count of COUNTS) {
          const form: string | undefined = wording[plurals.select(count)] ?? wording.other;
          assert.ok(form, `${key} has no form for ${count}`);
          assert.ok(count <= 1 || form.includes('{count}'), `${key} hides the count ${count}`);
        }
      }
    }
  });
}
