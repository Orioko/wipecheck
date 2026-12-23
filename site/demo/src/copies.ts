import type { BackupProgress, BackupSummary, Comparison, CopyCheck } from '../../../web/src/types.ts';
import { nameByTime, toLocalTime } from './clock.ts';
import { placeOf, putCopy, putProgram } from './disk/copyOnDisk.ts';
import type { Disk } from './disk/Disk.ts';
import { join } from './disk/paths.ts';
import { findItem } from './madeUpItems.ts';
import { moveBytes } from './work.ts';

const FILES_IN_COPY = 1932;

const findItems = (ids: string[]) => ids.flatMap((id) => findItem(id) ?? []);

const toPieces = (ids: string[]) => findItems(ids).map(({ title, sizeBytes }) => ({ label: title, bytes: sizeBytes ?? 0 }));

interface Guide {
  name: string;
  page: string;
}

/** The copies that exist only until the page is closed. */
export class Copies {
  hasPassword = false;
  private last: Comparison | null = null;
  private readonly guides = new Map<string, Guide>();
  private readonly disk: Disk;

  constructor(disk: Disk) {
    this.disk = disk;
  }

  async make(ids: string[], destination: string, tell: (progress: BackupProgress) => void): Promise<BackupSummary> {
    const copied = await moveBytes(toPieces(ids), tell);
    const saved = ids.slice(0, copied);
    const items = findItems(saved);
    const createdAt = toLocalTime(new Date());
    const folder = join(destination, nameByTime('wipecheck-', createdAt));
    putCopy(this.disk, folder, items, this.hasPassword);
    putProgram(this.disk, destination);
    this.remember(saved, createdAt, folder, destination);
    return {
      folder,
      saved,
      failed: [],
      places: Object.fromEntries(items.map((item) => [item.id, placeOf(item)])),
      links: [],
      isEncrypted: this.hasPassword,
      hasProgram: true,
      cancelled: copied < ids.length,
    };
  }

  compare = () => this.last;

  addGuide(folder: string, name: string, page: string): void {
    this.guides.set(folder, { name, page });
    this.disk.put(join(folder, name), page.length);
  }

  guideOf = (folder: string): Guide => this.guides.get(folder)!;

  async check(tell: (progress: BackupProgress) => void): Promise<CopyCheck> {
    const saved = this.last?.saved ?? [];
    const checked = await moveBytes(toPieces(saved), tell);
    return {
      fileCount: FILES_IN_COPY,
      badFiles: [],
      badCount: 0,
      badItems: [],
      unknownCopies: 0,
      cancelled: checked < saved.length,
    };
  }

  private remember(ids: string[], createdAt: string, path: string, destination: string): void {
    if (ids.length === 0) return;
    const folder = { path, destination, isEncrypted: this.hasPassword, hasGuide: true, hasProgram: true };
    this.last = {
      createdAt,
      folder: destination,
      folders: [...(this.last?.folders ?? []), folder],
      saved: [...new Set([...(this.last?.saved ?? []), ...ids])],
      links: [],
      damaged: [],
      changed: [],
      isLocked: false,
    };
  }
}
