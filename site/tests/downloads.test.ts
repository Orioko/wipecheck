import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import project from '../../package.json' with { type: 'json' };
import { INSTALLER, PORTABLE } from '../src/lib/downloads.ts';

const readme = readFileSync(path.resolve(import.meta.dirname, '../../README.md'), 'utf8');

test('the README offers the files of the current version', () => {
  const links = readme.match(/https:\/\/[^\s)]+\/releases\/download\/[^\s)]+/g) ?? [];
  assert.deepEqual(new Set(links), new Set([INSTALLER, PORTABLE]));
  const versions = readme.match(/Wipecheck_\d+\.\d+\.\d+/g) ?? [];
  assert.deepEqual(new Set(versions), new Set([`Wipecheck_${project.version}`]));
});
