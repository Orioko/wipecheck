import assert from 'node:assert/strict';
import { globSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const SOURCES = path.resolve(import.meta.dirname, '../src');
const PROGRAM_NAME = 'Wipecheck';

/** An arrow of a function type is not the end of a tag. */
const TEXT_BETWEEN_TAGS = /(?<!=)>([^<>{}=;()]*\p{L}{2}[^<>{}=;()]*)</gu;
const TEXT_IN_ATTRIBUTE = /\b(?:title|alt|aria-label|placeholder)="([^"]*\p{L}{2}[^"]*)"/gu;

function findTexts(code: string): string[] {
  const found = [TEXT_BETWEEN_TAGS, TEXT_IN_ATTRIBUTE].flatMap((pattern) => [...code.matchAll(pattern)]);
  return found.map((match) => match[1]!.trim());
}

const isPath = (text: string) => /^[A-Z]:\\/.test(text);

test('components take every text from the locales', () => {
  const files = globSync('**/*.tsx', { cwd: SOURCES });
  assert.ok(files.length > 10);
  for (const file of files) {
    const texts = findTexts(readFileSync(path.join(SOURCES, file), 'utf8'));
    const untranslated = texts.filter((text) => text !== PROGRAM_NAME && !isPath(text));
    assert.deepEqual(untranslated, [], `${file}: move the text to locales/*.json`);
  }
});

test('the search for texts notices the usual places', () => {
  assert.deepEqual(findTexts('<button title="Open it">\n  Save a copy\n</button>'), ['Save a copy', 'Open it']);
  assert.deepEqual(findTexts('onOpen: () => Promise<void>'), []);
  assert.deepEqual(findTexts("<b className=\"tag\">{t('item.private')}</b>"), []);
});
