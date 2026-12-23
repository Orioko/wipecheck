import assert from 'node:assert/strict';
import { test } from 'node:test';
import { layOutDrive } from '../src/lib/diskMap.ts';

test('every red square names something that would be lost', () => {
  const red = layOutDrive().filter(({ kind }) => kind === 'only');
  assert.equal(red.length, 8);
  for (const { item } of red) assert.equal(item?.fate, 'lost');
});

test('every visitor sees the same drive', () => {
  assert.deepEqual(layOutDrive(), layOutDrive());
});

test('most of the drive comes back by itself', () => {
  const cells = layOutDrive();
  assert.ok(cells.filter(({ kind }) => kind === 'returns').length > cells.length / 2);
});
