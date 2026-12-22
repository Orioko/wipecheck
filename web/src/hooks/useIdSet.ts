import { useCallback, useState } from 'react';

export interface IdSet {
  ids: ReadonlySet<string>;
  toggle: (ids: string[], isIncluded: boolean) => void;
}

export function useIdSet(first: () => Iterable<string> = () => []): IdSet {
  const [ids, setIds] = useState<ReadonlySet<string>>(() => new Set(first()));

  const toggle = useCallback((changed: string[], isIncluded: boolean) => {
    setIds((current) => {
      const next = new Set(current);
      for (const id of changed) {
        if (isIncluded) next.add(id);
        else next.delete(id);
      }
      return next;
    });
  }, []);

  return { ids, toggle };
}
