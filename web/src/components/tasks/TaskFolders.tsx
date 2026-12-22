import type { ReportItem } from '../../types.ts';
import { FilePath } from '../ui/FilePath.tsx';

export function TaskFolders({ items, areNamesHidden }: { items: ReportItem[]; areNamesHidden: boolean }) {
  return (
    <ul className="task__folders">
      {items.map((item) => (
        <li key={item.id}>
          <FilePath path={item.path} isHidden={areNamesHidden} />
        </li>
      ))}
    </ul>
  );
}
