import { useCallback, useState } from 'react';
import type { ReportItem } from '../types.ts';

const copyableIds = (items: ReportItem[]) => new Set(items.filter((item) => item.canCopy).map((item) => item.id));

export function useSelection(items: ReportItem[]) {
  const [selectedIds, setSelectedIds] = useState(() => copyableIds(items));

  const toggle = useCallback((ids: string[], isSelected: boolean) => {
    setSelectedIds((current) => {
      const next = new Set(current);
      for (const id of ids) {
        if (isSelected) next.add(id);
        else next.delete(id);
      }
      return next;
    });
  }, []);

  return { selectedIds, toggle };
}
