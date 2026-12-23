import { pause } from '../../../web/src/lib/pause.ts';
import type {
  BackupProgress,
  FoundCopy,
  InstallProgress,
  Message,
  ProgramsReport,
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
const OBSTACLES = new Map<string, Message>([['screenshots', { key: 'steamMissing' }]]);

const PROGRAMS: ProgramsReport = {
  hasWinget: true,
  byHand: ['Epson Scan 2', 'Wacom Tablet'],
  programs: [
    { id: 'BlenderFoundation.Blender', name: 'Blender', isComponent: false, isInstalled: false },
    { id: 'Google.Chrome', name: 'Google Chrome', isComponent: false, isInstalled: true },
    { id: 'Obsidian.Obsidian', name: 'Obsidian', isComponent: false, isInstalled: false },
    { id: 'Valve.Steam', name: 'Steam', isComponent: false, isInstalled: false },
    { id: 'Telegram.TelegramDesktop', name: 'Telegram Desktop', isComponent: false, isInstalled: false },
    { id: 'Microsoft.VisualStudioCode', name: 'Visual Studio Code', isComponent: false, isInstalled: false },
  ],
};

const isInCopy = ({ fate, canCopy, path }: ReportItem) => fate === 'lost' && canCopy && !path.startsWith('D:');

function toRestoreItem(item: ReportItem, copiedAt: string): RestoreItem {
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
    obstacle: OBSTACLES.get(id) ?? null,
    openApp: null,
    isComplete: true,
    isEncrypted: false,
    olderFiles: 0,
  };
}

/** What was saved before the old Windows was wiped. */
export const findCopy = (): FoundCopy => ({
  id: 'copy',
  folder: 'E:\\wipecheck-backup',
  pcName: 'SAM-PC',
  createdAt: toLocalTime(yesterday()),
  itemCount: ITEMS.filter(isInCopy).length,
  isFromOtherWindows: true,
  password: 'nothing',
});

export function openCopy(): RestoreReport {
  const copy = findCopy();
  return {
    copy,
    items: ITEMS.filter(isInCopy).map((item) => toRestoreItem(item, copy.createdAt)),
    drives: [],
    absent: [],
    replaced: [],
    hasProgramList: true,
    programs: PROGRAMS,
    hasChecksums: true,
    lockedCopies: 0,
  };
}

export async function putBack(
  ids: string[],
  replaces: boolean,
  tell: (progress: BackupProgress) => void,
): Promise<RestoreSummary> {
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

export async function install(ids: string[], tell: (progress: InstallProgress) => void): Promise<void> {
  const work = startWork();
  for (const id of ids) {
    if (work.isStopped) return;
    tell({ id, outcome: null });
    await pause(INSTALL_MS);
    tell({ id, outcome: { state: 'installed' } });
  }
}
