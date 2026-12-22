import { TriangleAlert } from 'lucide-react';
import type { Restore } from '../../hooks/useRestore.ts';
import { canPutBack, isSettled, stateOf } from '../../lib/restore.ts';
import type { RestoreItem } from '../../types.ts';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';

interface RowMarkProps {
  item: RestoreItem;
  restore: Restore;
  titleId: string;
}

/** A checkbox only where the common button can do something. */
export function RowMark({ item, restore, titleId }: RowMarkProps) {
  const { results, unticked, isBusy, tick } = restore;
  const isDamaged = results.get(item.id)?.failure?.isFinal;
  if (isSettled(stateOf(item, results)) && !isDamaged) return <DrawnCheck />;
  if (!canPutBack(item, results)) return <TriangleAlert className="item__alert" aria-hidden="true" />;
  return (
    <input
      className="checkbox"
      type="checkbox"
      aria-labelledby={titleId}
      checked={!unticked.has(item.id)}
      disabled={isBusy}
      onChange={(event) => tick([item.id], event.target.checked)}
    />
  );
}
