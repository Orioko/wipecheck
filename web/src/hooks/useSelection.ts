import { useCallback, useState } from 'react';
import type { ReportItem } from '../types.ts';

export interface Selection {
  ids: Set<string>;
  toggle: (ids: string[], isSelected: boolean) => void;
}

const copyableIds = (items: ReportItem[]) => new Set(items.filter((item) => item.canCopy).map((item) => item.id));

export function useSelection(selectedAtFirst: ReportItem[]): Selection {
  const [ids, setIds] = useState(() => copyableIds(selectedAtFirst));

  const toggle = useCallback((changed: string[], isSelected: boolean) => {
    setIds((current) => {
      const next = new Set(current);
      for (const id of changed) {
        if (isSelected) next.add(id);
        else next.delete(id);
      }
      return next;
    });
  }, []);

  return { ids, toggle };
}
