import { useMemo } from 'react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { findSharedReason } from '../../lib/sharedReason.ts';
import type { ReportItem } from '../../types.ts';
import { LongList } from '../ui/LongList.tsx';
import { ItemRow } from './ItemRow.tsx';
import type { RowContext } from './rows.ts';

export function ItemList({ items, rows }: { items: ReportItem[]; rows: RowContext }) {
  const { say } = useTranslation();
  const sharedReason = useMemo(() => findSharedReason(items), [items]);
  return (
    <div className="items">
      {sharedReason && <p className="items__reason">{say(sharedReason, rows.areNamesHidden)}</p>}
      <LongList items={items}>
        {(item) => <ItemRow key={item.id} item={item} rows={rows} isReasonKnown={sharedReason !== null} />}
      </LongList>
    </div>
  );
}
