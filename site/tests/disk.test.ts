import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Disk } from '../demo/src/disk/Disk.ts';
import { isInside, join, parentOf } from '../demo/src/disk/paths.ts';
import { createNewPc, createOldPc } from '../demo/src/disk/pcs.ts';
import { DRIVES } from '../demo/src/madeUpDrives.ts';
import { ITEMS } from '../demo/src/madeUpItems.ts';

const namesIn = (disk: Disk, folder: string) => disk.list(folder).map(({ name }) => name);

test('a drive keeps its backslash on the way in and out', () => {
  assert.equal(join('E:\\', 'copy'), 'E:\\copy');
  assert.equal(join('E:\\copy', 'code\\shop'), 'E:\\copy\\code\\shop');
  assert.deepEqual(['E:\\copy\\code', 'E:\\copy', 'E:\\'].map(parentOf), ['E:\\copy', 'E:\\', '']);
});

test('a folder with a longer name is not inside', () => {
  assert.ok(isInside('c:\\users\\sam\\Documents', 'C:\\Users'));
  assert.ok(isInside('D:\\Photos', 'D:\\'));
  assert.ok(!isInside('C:\\Users 2', 'C:\\Users'));
});

test('a disk adds to a folder, and shows folders before files', () => {
  const disk = new Disk();
  disk.put('C:\\a', { 'z.txt': 1, inner: { 'b.txt': 2 } });
  disk.put('C:\\a\\inner', { 'c.txt': 3 });
  assert.deepEqual(namesIn(disk, 'C:\\a'), ['inner', 'z.txt']);
  assert.deepEqual(namesIn(disk, 'C:\\a\\inner'), ['b.txt', 'c.txt']);
  assert.deepEqual(namesIn(disk, 'C:\\nowhere'), []);
  assert.equal(disk.folderOf('C:\\a\\z.txt'), 'C:\\a');
});

test('every item of the report has files to show', () => {
  const disk = createOldPc();
  for (const { id, path } of ITEMS) {
    if (path) assert.ok(namesIn(disk, disk.folderOf(path)).length > 0, `add files of "${id}" to madeUpFiles.ts`);
  }
});

test('both PCs have the drives that the program offers', () => {
  for (const disk of [createOldPc(), createNewPc()]) {
    assert.deepEqual(disk.list('').map(({ path }) => path), DRIVES.map(({ root }) => root));
  }
});

test('a new Windows has nothing of the old one', () => {
  const disk = createNewPc();
  assert.deepEqual(namesIn(disk, 'C:\\Users\\sam\\Documents'), []);
  assert.ok(!disk.has('C:\\Recordings'));
  assert.ok(disk.has('D:\\Photos'));
});
