import type { SkippedLink } from '../../types.ts';
import { showLink } from '../../lib/backend.ts';
import { FolderRow } from '../ui/FolderRow.tsx';

/** The folders that the links lead to, each with a button that opens it. */
export function LinkList({ links, areNamesHidden }: { links: SkippedLink[]; areNamesHidden: boolean }) {
  return (
    <ul className="task__folders">
      {links.map(({ path, target }) => (
        <FolderRow key={path} path={target} areNamesHidden={areNamesHidden} onOpen={() => showLink(path)} />
      ))}
    </ul>
  );
}
