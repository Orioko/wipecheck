import type { BackupSummary, SkippedLink } from '../types.ts';

/** Every attempt makes a folder of its own inside the destination. */
export interface CopyFolder {
  path: string;
  destination: string;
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

export function addSummary({ saved, folders, links }: Copy, summary: BackupSummary, destination: string): Copy {
  const isNew = ({ path }: SkippedLink) => !links.some((known) => known.path === path);
  return {
    saved: new Set([...saved, ...summary.saved]),
    folders: summary.saved.length > 0 ? [...folders, { path: summary.folder, destination }] : folders,
    links: [...links, ...summary.links.filter(isNew)],
  };
}
