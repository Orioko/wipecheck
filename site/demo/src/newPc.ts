import type {
  BackupProgress,
  Message,
  ReportItem,
  RestoreItem,
  RestoreReport,
  RestoreSummary,
} from '../../../web/src/types.ts';
import { nameByTime, toLocalTime } from './clock.ts';
import type { Disk } from './disk/Disk.ts';
import { contentOf } from './disk/madeUpFiles.ts';
import { baseName, join } from './disk/paths.ts';
import { GIT_CONFIG, GIT_CONFIG_BYTES, HOME } from './disk/pcs.ts';
import { SYSTEM_DRIVE } from './madeUpDrives.ts';
import { findItem } from './madeUpItems.ts';
import type { Programs } from './programs.ts';
import type { SavedCopy } from './savedCopy.ts';
import { moveBytes } from './work.ts';

const SETTINGS = new Set(['wifi', 'variables']);
/** The new Windows already has a file of this name with something else in it. */
const DIFFERENT = new Map([['git-config', GIT_CONFIG]]);
const NEEDS_STEAM = new Set(['screenshots']);

/** Windows was installed again, and only the copy knows what was there before. */
export class NewPc {
  private readonly disk: Disk;
  private readonly copy: SavedCopy;
  private readonly programs: Programs;
  private readonly folders = new Map<string, string>();
  private readonly drives = new Map<string, string>();
  private readonly returned = new Set<string>();

  constructor(disk: Disk, copy: SavedCopy, programs: Programs) {
    this.disk = disk;
    this.copy = copy;
    this.programs = programs;
  }

  openCopy = (): RestoreReport => ({
    copy: this.copy.describe(),
    items: this.copy.items.map((item) => this.toRestoreItem(item)),
    drives: [...this.drives].map(([drive, folder]) => ({ drive, folder })),
    absent: [],
    replaced: [],
    hasProgramList: true,
    programs: this.programs.list(),
    hasChecksums: true,
    lockedCopies: 0,
  });

  moveItem(id: string, folder: string): RestoreReport {
    this.copy.checkFolder(folder);
    this.folders.set(id, folder);
    return this.openCopy();
  }

  moveDrive(drive: string, folder: string): RestoreReport {
    this.copy.checkFolder(folder);
    this.drives.set(drive, folder);
    return this.openCopy();
  }

  async putBack(ids: string[], replaces: boolean, tell: (progress: BackupProgress) => void): Promise<RestoreSummary> {
    const items = ids.flatMap((id) => findItem(id) ?? []);
    const pieces = items.map(({ title, sizeBytes }) => ({ label: title, bytes: sizeBytes ?? 0 }));
    const reached = items.slice(0, await moveBytes(pieces, tell));
    const isDifferent = ({ id }: ReportItem) => !replaces && DIFFERENT.has(id);
    const returned = reached.filter((item) => !isDifferent(item));
    const replaced = replaces && returned.length > 0 ? [this.setAside(returned)] : [];
    for (const item of returned) this.receive(item);
    return {
      returned: returned.map(({ id }) => id),
      different: reached.filter(isDifferent).map(({ id }) => ({ id, files: [DIFFERENT.get(id)!], fileCount: 1 })),
      failed: [],
      replaced,
      cancelled: reached.length < items.length,
    };
  }

  /** Where the files of an item go. */
  placeOf(item: ReportItem): string {
    const folder = this.folders.get(item.id);
    return folder ? join(folder, baseName(this.copy.folderOf(item))) : item.path;
  }

  /** Whether a scan of this PC finds the item in its usual place. */
  has = ({ id, path }: ReportItem): boolean =>
    this.returned.has(id) || path === GIT_CONFIG || (path !== '' && !path.startsWith(SYSTEM_DRIVE));

  private receive(item: ReportItem): void {
    if (item.path) this.disk.put(this.placeOf(item), contentOf(item) ?? {});
    if (!this.folders.has(item.id)) this.returned.add(item.id);
  }

  /** The files that were on this PC move to a folder that repeats their old place. */
  private setAside(items: ReportItem[]): string {
    const folder = join(HOME, nameByTime('wipecheck-replaced-', toLocalTime(new Date())));
    for (const { path } of items) this.disk.put(join(folder, path.replace(':', '')), GIT_CONFIG_BYTES);
    return folder;
  }

  private findObstacle({ id }: ReportItem): Message | null {
    const needsSteam = NEEDS_STEAM.has(id) && !this.programs.hasSteam && !this.folders.has(id);
    return needsSteam ? { key: 'steamMissing' } : null;
  }

  private toRestoreItem(item: ReportItem): RestoreItem {
    const { id, category, title, titleIsPrivate, sensitive, sizeBytes, path } = item;
    return {
      id,
      category,
      title,
      titleIsPrivate,
      sensitive,
      sizeBytes: sizeBytes ?? 0,
      oldPath: path,
      path: this.placeOf(item),
      copiedAt: this.copy.createdAt,
      isSetting: SETTINGS.has(id),
      obstacle: this.findObstacle(item),
      openApp: null,
      isComplete: true,
      isEncrypted: false,
      olderFiles: 0,
    };
  }
}
