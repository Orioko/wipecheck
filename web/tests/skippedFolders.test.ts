import assert from 'node:assert/strict';
import { test } from 'node:test';
import { foldersOnly, withFolder, withoutFolder } from '../src/settings/skippedFolders.ts';
import { sampleDrive } from './samples.ts';

const drives = [
  sampleDrive({ root: 'C:\\', isSystem: true }),
  sampleDrive({ root: 'D:\\' }),
];

test('the drive with Windows cannot be skipped', () => {
  assert.deepEqual(withFolder([], 'C:\\', drives), []);
  assert.deepEqual(withFolder([], 'C:\\Games', drives), ['C:\\Games']);
});

test('a folder is listed once in any letter case', () => {
  assert.deepEqual(withFolder(['D:\\Movies'], 'd:\\movies', drives), ['D:\\Movies']);
  assert.deepEqual(withoutFolder(['D:\\Movies', 'D:\\'], 'd:\\MOVIES'), ['D:\\']);
});

test('only connected drives are left out of the list of folders', () => {
  assert.deepEqual(foldersOnly(['D:\\', 'F:\\', 'D:\\Movies'], drives), ['F:\\', 'D:\\Movies']);
});
