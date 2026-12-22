import { openBackup } from '../../lib/backend.ts';
import type { CopyFolder } from '../../lib/copy.ts';
import { FolderRow } from '../ui/FolderRow.tsx';

/** Only all the folders together are the copy. */
export function CopyFolders({ folders, areNamesHidden }: { folders: CopyFolder[]; areNamesHidden: boolean }) {
  return (
    <ul className="folders">
      {folders.map(({ path }) => (
        <FolderRow key={path} path={path} areNamesHidden={areNamesHidden} onOpen={() => openBackup(path)} />
      ))}
    </ul>
  );
}
