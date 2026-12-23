import type { BackupSummary, SkippedLink } from '../types.ts';

/** Every attempt makes a folder of its own inside the destination. */
export interface CopyFolder {
  path: string;
  destination: string;
  /** There is a page in it that says how to put the files back. */
  hasGuide: boolean;
  /** The files in it open only with a password. */
  isEncrypted: boolean;
  /** The program itself lies next to it. */
  hasProgram: boolean;
}

/** Everything that was saved since the scan. Several attempts add up to one copy. */
export interface Copy {
  /** Items that are completely in one of the folders. */
  saved: ReadonlySet<string>;
  folders: CopyFolder[];
  links: SkippedLink[];
}

export const NO_COPY: Copy = { saved: new Set(), folders: [], links: [] };

export const withoutIncomplete = (summary: BackupSummary, inUse: ReadonlySet<string>): BackupSummary => ({
  ...summary,
  saved: summary.saved.filter((id) => !inUse.has(id)),
});

/** Also when no item is complete, because the files that were copied may be the only ones left one day. */
export const hasFiles = ({ places }: BackupSummary) => Object.keys(places).length > 0;

/** The password can be set or removed between two attempts, so it may protect only a part of the copy. */
export function findSecrecy(folders: CopyFolder[]): 'open' | 'partly' | 'encrypted' {
  if (folders.every((folder) => !folder.isEncrypted)) return 'open';
  return folders.every((folder) => folder.isEncrypted) ? 'encrypted' : 'partly';
}

export function addSummary(
  { saved, folders, links }: Copy,
  summary: BackupSummary,
  destination: string,
  hasGuide: boolean,
): Copy {
  const isNew = ({ path }: SkippedLink) => !links.some((known) => known.path === path);
  const { isEncrypted, hasProgram } = summary;
  const folder = { path: summary.folder, destination, hasGuide, isEncrypted, hasProgram };
  return {
    saved: new Set([...saved, ...summary.saved]),
    folders: hasFiles(summary) ? [...folders, folder] : folders,
    links: [...links, ...summary.links.filter(isNew)],
  };
}
