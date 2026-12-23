import assert from 'node:assert/strict';
import { globSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { LOCALES } from '../src/i18n/locales.ts';

const SOURCES = path.resolve(import.meta.dirname, '../src');
const code = globSync('**/*.{ts,tsx}', { cwd: SOURCES })
  .map((file) => readFileSync(path.join(SOURCES, file), 'utf8'))
  .join('\n');

/** `task.${kind}.title` stands for every key of this shape. */
const patterns = [...code.matchAll(/`([a-zA-Z]+\.[^`\s]*\$\{[^`\s]*)`/g)].map(
  ([, text]) => new RegExp(`^${text!.replaceAll('.', '\\.').replace(/\$\{[^}]*\}/g, '[a-zA-Z]+')}$`),
);

test('every text of the interface is used', () => {
  const unused = Object.keys(LOCALES.en.interface).filter(
    (key) => !code.includes(`'${key}'`) && !code.includes(`"${key}"`) && !patterns.some((pattern) => pattern.test(key)),
  );
  assert.deepEqual(unused, [], 'remove these keys from locales/*.json');
});
