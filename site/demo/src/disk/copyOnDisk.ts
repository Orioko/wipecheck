import { createTranslator } from '../../../../web/src/i18n/translator.ts';
import type { ReportItem } from '../../../../web/src/types.ts';
import type { Disk, Folder } from './Disk.ts';
import { filesOf } from './madeUpFiles.ts';
import { join } from './paths.ts';

const KB = 1024;
const MB = 1024 * KB;
const FORBIDDEN = /[<>:"/\\|?*]/g;

/** Folders in a copy have English names in every language, as in the program. */
const { say } = createTranslator('en');

/** Where a copy keeps the files of an item. */
export const placeOf = ({ category, title }: ReportItem): string => `${category}\\${say(title).replace(FORBIDDEN, '')}`;

/** Every file gets another ending, and only the password opens it. */
const encrypt = (folder: Folder): Folder =>
  Object.fromEntries(
    Object.entries(folder).map(([name, content]) =>
      typeof content === 'number' ? [`${name}.age`, content] : [name, encrypt(content)],
    ),
  );

export function putCopy(disk: Disk, folder: string, items: ReportItem[], isEncrypted = false): void {
  disk.put(join(folder, 'checksums.sha256'), 212 * KB);
  disk.put(join(folder, 'pc.json'), KB);
  disk.put(join(folder, isEncrypted ? 'manifest-encrypted.json' : 'manifest.json'), 9 * KB);
  if (isEncrypted) disk.put(join(folder, 'wipecheck-key.age'), KB);
  for (const item of items) {
    const files = filesOf(item);
    disk.put(join(folder, placeOf(item)), isEncrypted ? encrypt(files) : files);
  }
}

/** The program lies next to its copies. */
export const putProgram = (disk: Disk, destination: string): void =>
  disk.put(join(destination, 'Wipecheck.exe'), 9.4 * MB);
