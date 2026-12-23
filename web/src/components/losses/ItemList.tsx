import { useMemo, type ReactNode } from 'react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { findSharedReason } from '../../lib/sharedReason.ts';
import type { ReportItem } from '../../types.ts';
import { LongList } from '../ui/LongList.tsx';
import { ItemRow } from './ItemRow.tsx';
import type { RowContext } from './rows.ts';

interface ItemListProps {
  items: ReportItem[];
  rows: RowContext;
  /** Stands under the last row as soon as no row is hidden. */
  after?: ReactNode;
}

/** There can be more than a hundred rows, and the user has to be able to see them all. */
const STEP = 100;

export function ItemList({ items, rows, after }: ItemListProps) {
  const { say } = useTranslation();
  const sharedReason = useMemo(() => findSharedReason(items), [items]);
  return (
    <div className="items">
      {sharedReason && <p className="items__reason">{say(sharedReason, rows.areNamesHidden)}</p>}
      <LongList items={items} step={STEP} after={after}>
        {(item) => <ItemRow key={item.id} item={item} rows={rows} isReasonKnown={sharedReason !== null} />}
      </LongList>
    </div>
  );
}
