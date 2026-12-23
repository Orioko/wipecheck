import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LANGUAGES, LOCALES, type Locale } from '../src/i18n/locales.ts';
import { checkPlurals, checkTranslation } from './wordings.ts';

const SECTIONS = ['interface', 'messages'] as const;

for (const language of LANGUAGES) {
  const locale: Locale = LOCALES[language];

  test(`${language} has the same texts and placeholders as English`, () => {
    for (const section of SECTIONS) checkTranslation(locale[section], LOCALES.en[section]);
    assert.equal(locale.units.length, LOCALES.en.units.length);
  });

  test(`${language} has a form for every count and never drops the number`, () => {
    for (const section of SECTIONS) checkPlurals(locale[section], language);
  });
}
