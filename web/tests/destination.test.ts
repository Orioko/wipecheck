import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isUnsafe, letterOf, sortDrives, suggestDrive } from '../src/lib/destination.ts';
import { sampleDrive } from './samples.ts';

const windows = sampleDrive({ root: 'C:\\', isSystem: true, freeBytes: 9000 });
const small = sampleDrive({ root: 'D:\\', freeBytes: 100 });
const large = sampleDrive({ root: 'E:\\', freeBytes: 500 });
const stick = sampleDrive({ root: 'F:\\', kind: 'removable', isPortable: true, freeBytes: 200 });
const usbDisk = sampleDrive({ root: 'H:\\', isPortable: true, freeBytes: 300 });

test('the drive with Windows is never suggested', () => {
  assert.equal(suggestDrive([windows], 'reinstall', 10), undefined);
  assert.equal(suggestDrive([windows], 'newPc', 10), undefined);
});

test('the roomiest drive that can hold the copy is suggested', () => {
  assert.equal(suggestDrive([windows, small, large, stick], 'reinstall', 10), large);
  assert.equal(suggestDrive([windows, small], 'reinstall', 100), undefined);
});

test('a drive on the disk of Windows is not suggested for a reinstall', () => {
  const beside = sampleDrive({ root: 'G:\\', isBesideWindows: true, freeBytes: 900 });
  const unknown = sampleDrive({ root: 'V:\\', isBesideWindows: null, freeBytes: 800 });
  assert.equal(suggestDrive([windows, beside, unknown, small], 'reinstall', 10), small);
  assert.equal(suggestDrive([windows, beside, unknown], 'reinstall', 10), undefined);
});

test('for a new PC only a drive that can be taken along is suggested', () => {
  assert.equal(suggestDrive([windows, small, large, stick, usbDisk], 'newPc', 10), usbDisk);
  assert.equal(suggestDrive([windows, small, large], 'newPc', 10), undefined);
});

test('a folder in the cloud is not taken for a drive', () => {
  const cloud = sampleDrive({ root: 'G:\\', label: 'Google Drive', freeBytes: 900 });
  assert.equal(suggestDrive([windows, small, cloud], 'reinstall', 10), small);
});

test('the suggested drive is the first in the list, and the drive with Windows is the last', () => {
  const sorted = sortDrives([windows, small, stick, large], stick, 150);
  assert.deepEqual(sorted.map(({ root }) => root), ['F:\\', 'E:\\', 'D:\\', 'C:\\']);
});

test('any folder on the drive with Windows is unsafe', () => {
  assert.ok(isUnsafe('c:\\backup', 'C:'));
  assert.ok(!isUnsafe('D:\\C\\backup', 'C:'));
});

test('a network folder has no letter', () => {
  assert.equal(letterOf('D:\\copies'), 'D:');
  assert.equal(letterOf('\\\\server\\copies'), null);
});
