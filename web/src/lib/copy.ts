import type { BackupSummary, ComparedFolder, SkippedLink } from '../types.ts';

/** Every attempt makes a folder of its own inside the destination. */
export type CopyFolder = ComparedFolder;

/** Everything that is saved. Several attempts add up to one copy. */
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

export function joinCopies(one: Copy, other: Copy): Copy {
  const isNew = ({ path }: { path: string }, known: { path: string }[]) => known.every((item) => item.path !== path);
  return {
    saved: new Set([...one.saved, ...other.saved]),
    folders: [...one.folders, ...other.folders.filter((folder) => isNew(folder, one.folders))],
    links: [...one.links, ...other.links.filter((link) => isNew(link, one.links))],
  };
}

export function addSummary(copy: Copy, summary: BackupSummary, destination: string, hasGuide: boolean): Copy {
  const { folder: path, saved, links, isEncrypted, hasProgram } = summary;
  const folders = hasFiles(summary) ? [{ path, destination, hasGuide, isEncrypted, hasProgram }] : [];
  return joinCopies(copy, { saved: new Set(saved), folders, links });
}
