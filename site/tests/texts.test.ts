import assert from 'node:assert/strict';
import { globSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { LANGUAGES } from '../../web/src/i18n/locales.ts';
import { findHardcodedTexts } from '../../web/tests/findTexts.ts';
import { checkPlurals, checkTranslation } from '../../web/tests/wordings.ts';
import { PAGE_TEXTS } from '../src/i18n/texts.ts';

const SITE = path.resolve(import.meta.dirname, '..');

for (const language of LANGUAGES) {
  test(`the page has every text in ${language}`, () => {
    checkTranslation(PAGE_TEXTS[language], PAGE_TEXTS.en);
    checkPlurals(PAGE_TEXTS[language], language);
  });
}

test('the page takes every text from the locales', () => {
  const { fileCount, found } = findHardcodedTexts(SITE);
  assert.ok(fileCount > 10);
  assert.deepEqual(found, {}, 'move the text to site/locales/*.json');
});

test('every text of the page is used', () => {
  const code = globSync('{src,demo}/**/*.{ts,tsx}', { cwd: SITE })
    .map((file) => readFileSync(path.join(SITE, file), 'utf8'))
    .join('\n');
  const patterns = [...code.matchAll(/`([a-z]+\.\$\{[a-z]+\}\.[a-z]+)`/g)].map(
    ([, text]) => new RegExp(`^${text!.replaceAll('.', '\\.').replace(/\$\{[^}]*\}/g, '[a-z]+')}$`),
  );
  const unused = Object.keys(PAGE_TEXTS.en).filter(
    (key) => !code.includes(`'${key}'`) && !patterns.some((pattern) => pattern.test(key)),
  );
  assert.deepEqual(unused, [], 'remove these keys from site/locales/*.json');
});
