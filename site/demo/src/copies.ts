import type { BackupProgress, BackupSummary, Comparison, CopyCheck } from '../../../web/src/types.ts';
import { toLocalTime } from './clock.ts';
import { findItem } from './madeUpItems.ts';
import { moveBytes } from './work.ts';

const FILES_IN_COPY = 1932;

const toPieces = (ids: string[]) =>
  ids.flatMap((id) => {
    const item = findItem(id);
    return item ? [{ label: item.title, bytes: item.sizeBytes ?? 0 }] : [];
  });

/** The copies that exist only until the page is closed. */
export class Copies {
  hasPassword = false;
  private last: Comparison | null = null;

  async make(ids: string[], destination: string, tell: (progress: BackupProgress) => void): Promise<BackupSummary> {
    const copied = await moveBytes(toPieces(ids), tell);
    const saved = ids.slice(0, copied);
    const createdAt = toLocalTime(new Date());
    const folder = `${destination}\\wipecheck-${createdAt.replace(/[T:]/g, '-')}`;
    this.remember(saved, createdAt, folder, destination);
    return {
      folder,
      saved,
      failed: [],
      places: Object.fromEntries(saved.map((id) => [id, `${findItem(id)?.category}\\${id}`])),
      links: [],
      isEncrypted: this.hasPassword,
      hasProgram: true,
      cancelled: copied < ids.length,
    };
  }

  compare = () => this.last;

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
