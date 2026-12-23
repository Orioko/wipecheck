import { ITEMS } from '../madeUpItems.ts';
import { Disk, type Folder } from './Disk.ts';
import { contentOf } from './madeUpFiles.ts';

const MB = 1024 ** 2;

export const HOME = 'C:\\Users\\sam';
/** The new Windows has this file as well. */
export const GIT_CONFIG = `${HOME}\\.gitconfig`;
export const GIT_CONFIG_BYTES = 96;

const WINDOWS: Folder = {
  'Program Files': { 'Windows Defender': { 'MsMpEng.exe': MB } },
  Users: { Public: {}, sam: { Desktop: {}, Documents: {}, Downloads: {}, Music: {}, Pictures: {}, Videos: {} } },
  Windows: { 'explorer.exe': 5 * MB, 'notepad.exe': MB },
};

/** Things that no part of the report is about. */
const BESIDE: Record<string, Folder> = {
  'D:\\': { Installers: { 'printer-driver.exe': 184 * MB }, Movies: { 'Holiday 2019.mkv': 2100 * MB } },
  'E:\\': { 'For Anna': { 'Wedding.zip': 3400 * MB } },
};

function createPc(isThere: (path: string) => boolean): Disk {
  const disk = new Disk();
  disk.put('C:\\', WINDOWS);
  for (const [drive, folders] of Object.entries(BESIDE)) disk.put(drive, folders);
  for (const item of ITEMS) if (item.path && isThere(item.path)) disk.put(item.path, contentOf(item) ?? {});
  return disk;
}

export const createOldPc = (): Disk => createPc(() => true);

/** Windows is new, and other drives still have everything. */
export function createNewPc(): Disk {
  const disk = createPc((path) => !path.startsWith('C:'));
  disk.put(GIT_CONFIG, GIT_CONFIG_BYTES);
  return disk;
}
