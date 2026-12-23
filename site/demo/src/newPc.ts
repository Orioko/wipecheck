import { pause } from '../../../web/src/lib/pause.ts';
import type {
  BackupProgress,
  FoundCopy,
  InstallProgress,
  Message,
  ReportItem,
  RestoreItem,
  RestoreReport,
  RestoreSummary,
} from '../../../web/src/types.ts';
import { toLocalTime, yesterday } from './clock.ts';
import { findItem, ITEMS } from './madeUpItems.ts';
import { moveBytes, startWork } from './work.ts';

const INSTALL_MS = 900;
const SETTINGS = new Set(['wifi', 'variables']);
/** The new Windows already has a file of this name with something else in it. */
const DIFFERENT = new Map([['git-config', 'C:\\Users\\sam\\.gitconfig']]);
const STEAM = 'Valve.Steam';
const NEEDS_STEAM = new Set(['screenshots']);

const BY_HAND = ['Epson Scan 2', 'Wacom Tablet'];
const PROGRAMS = [
  { id: 'BlenderFoundation.Blender', name: 'Blender' },
  { id: 'Google.Chrome', name: 'Google Chrome' },
  { id: 'Obsidian.Obsidian', name: 'Obsidian' },
  { id: 'Valve.Steam', name: 'Steam' },
  { id: 'Telegram.TelegramDesktop', name: 'Telegram Desktop' },
  { id: 'Microsoft.VisualStudioCode', name: 'Visual Studio Code' },
];

const isInCopy = ({ fate, canCopy, path }: ReportItem) => fate === 'lost' && canCopy && !path.startsWith('D:');

function toRestoreItem(item: ReportItem, copiedAt: string, obstacle: Message | null): RestoreItem {
  const { id, category, title, titleIsPrivate, sensitive, path } = item;
  return {
    id,
    category,
    title,
    titleIsPrivate,
    sensitive,
    sizeBytes: item.sizeBytes ?? 0,
    oldPath: path,
    path,
    copiedAt,
    isSetting: SETTINGS.has(id),
    obstacle,
    openApp: null,
    isComplete: true,
    isEncrypted: false,
    olderFiles: 0,
  };
}

/** Windows was installed again, and only the copy knows what was there before. */
export class NewPc {
  private installed = new Set(['Google.Chrome']);

  findCopy = (): FoundCopy => ({
    id: 'copy',
    folder: 'E:\\wipecheck-backup',
    pcName: 'SAM-PC',
    createdAt: toLocalTime(yesterday()),
    itemCount: ITEMS.filter(isInCopy).length,
    isFromOtherWindows: true,
    password: 'nothing',
  });

  openCopy = (): RestoreReport => {
    const copy = this.findCopy();
    return {
      copy,
      items: ITEMS.filter(isInCopy).map((item) => toRestoreItem(item, copy.createdAt, this.findObstacle(item.id))),
      drives: [],
      absent: [],
      replaced: [],
      hasProgramList: true,
      programs: {
        hasWinget: true,
        byHand: BY_HAND,
        programs: PROGRAMS.map((program) => ({
          ...program,
          isComponent: false,
          isInstalled: this.installed.has(program.id),
        })),
      },
      hasChecksums: true,
      lockedCopies: 0,
    };
  };

  async putBack(ids: string[], replaces: boolean, tell: (progress: BackupProgress) => void): Promise<RestoreSummary> {
    const pieces = ids.map((id) => {
      const item = findItem(id);
      return { label: item?.title ?? { key: 'plain' as const, args: { text: id } }, bytes: item?.sizeBytes ?? 0 };
    });
    const reached = ids.slice(0, await moveBytes(pieces, tell));
    const isDifferent = (id: string) => !replaces && DIFFERENT.has(id);
    return {
      returned: reached.filter((id) => !isDifferent(id)),
      different: reached.filter(isDifferent).map((id) => ({ id, files: [DIFFERENT.get(id)!], fileCount: 1 })),
      failed: [],
      replaced: replaces ? [`C:\\wipecheck-replaced-${toLocalTime(new Date()).replace(/[T:]/g, '-')}`] : [],
      cancelled: reached.length < ids.length,
    };
  }

  async install(ids: string[], tell: (progress: InstallProgress) => void): Promise<void> {
    const work = startWork();
    for (const id of ids) {
      if (work.isStopped) return;
      tell({ id, outcome: null });
      await pause(INSTALL_MS);
      this.installed.add(id);
      tell({ id, outcome: { state: 'installed' } });
    }
  }

  private findObstacle(id: string): Message | null {
    return NEEDS_STEAM.has(id) && !this.installed.has(STEAM) ? { key: 'steamMissing' } : null;
  }
}
