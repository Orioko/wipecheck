import { openBackup } from '../../lib/backend.ts';
import type { CopyFolder } from '../../lib/copy.ts';
import { FolderRow } from '../ui/FolderRow.tsx';
import { GuideButton } from './GuideButton.tsx';

interface CopyFoldersProps {
  folders: CopyFolder[];
  areNamesHidden: boolean;
  /** Offers the page that every folder holds. */
  withGuide?: boolean;
}

/** Only all the folders together are the copy. */
export function CopyFolders({ folders, areNamesHidden, withGuide }: CopyFoldersProps) {
  return (
    <ul className="folders">
      {folders.map(({ path, hasGuide, isEncrypted }) => (
        <FolderRow
          key={path}
          path={path}
          isEncrypted={isEncrypted}
          areNamesHidden={areNamesHidden}
          onOpen={() => openBackup(path)}
        >
          {withGuide && hasGuide && <GuideButton folder={path} />}
        </FolderRow>
      ))}
    </ul>
  );
}
