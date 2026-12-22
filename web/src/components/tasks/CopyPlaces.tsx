import { openBackup } from '../../lib/backend.ts';
import { FolderRow } from '../ui/FolderRow.tsx';

/** A copy made in several attempts has several folders, and all of them are needed. */
export function CopyPlaces({ paths, areNamesHidden }: { paths: string[]; areNamesHidden: boolean }) {
  return (
    <ul className="folders">
      {paths.map((path) => (
        <FolderRow key={path} path={path} areNamesHidden={areNamesHidden} onOpen={() => openBackup(path)} />
      ))}
    </ul>
  );
}
