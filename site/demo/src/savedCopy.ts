import type { FoundCopy, Message, ReportItem } from '../../../web/src/types.ts';
import type { Act } from './answers.ts';
import { nameByTime, toLocalTime, yesterday } from './clock.ts';
import { placeOf, putCopy, putProgram } from './disk/copyOnDisk.ts';
import type { Disk } from './disk/Disk.ts';
import { driveOf, isInside, join, parentOf } from './disk/paths.ts';
import { DRIVES } from './madeUpDrives.ts';
import { ITEMS } from './madeUpItems.ts';

/** The program finds a copy in the usual folder by itself. In any other place the visitor has to choose it. */
const COPIES: Record<Act, { folder: string; pcName: string }> = {
  before: { folder: 'D:\\Backups\\wipecheck-backup', pcName: 'SAM-LAPTOP' },
  after: { folder: 'E:\\wipecheck-backup', pcName: 'SAM-PC' },
};

const LIST_OF_PROGRAMS = 'programs';
const isLost = ({ fate, canCopy, path }: ReportItem) => fate === 'lost' && canCopy && !path.startsWith('D:');
const isPortable = (drive: string) => DRIVES.some(({ root, isPortable }) => isPortable && root.startsWith(drive));

/** A copy that was made on another Windows. */
export class SavedCopy {
  readonly items = ITEMS.filter(isLost);
  /** The folder with all copies. */
  readonly folder: string;
  readonly createdAt = toLocalTime(yesterday());
  private readonly newest: string;
  private readonly pcName: string;

  constructor(act: Act, disk: Disk) {
    const { folder, pcName } = COPIES[act];
    this.folder = folder;
    this.pcName = pcName;
    this.newest = join(folder, nameByTime('wipecheck-', this.createdAt));
    putCopy(disk, this.newest, ITEMS.filter((item) => isLost(item) || item.id === LIST_OF_PROGRAMS));
    putProgram(disk, folder);
  }

  describe = (): FoundCopy => ({
    id: 'copy',
    folder: this.folder,
    pcName: this.pcName,
    createdAt: this.createdAt,
    itemCount: this.items.length,
    isFromOtherWindows: true,
    password: 'nothing',
  });

  /** The folder around the copies and every folder inside of them lead to the copy too. */
  findIn(folder: string): FoundCopy {
    if (folder !== parentOf(this.folder) && !isInside(folder, this.folder)) {
      throw { key: 'noCopyHere' } satisfies Message;
    }
    return this.describe();
  }

  folderOf = (item: ReportItem): string => join(this.newest, placeOf(item));

  /** Files that go from the copy to the same drive would still be only there. */
  checkFolder(folder: string): void {
    if (isInside(folder, this.folder)) throw { key: 'insideCopy' } satisfies Message;
    const drive = driveOf(folder);
    if (drive === driveOf(this.folder) && isPortable(drive)) {
      throw { key: 'onCopyDrive', args: { drive } } satisfies Message;
    }
  }
}
