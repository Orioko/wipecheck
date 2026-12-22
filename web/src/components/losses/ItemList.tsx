import { useMemo, useState } from 'react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { findSharedReason } from '../../lib/sharedReason.ts';
import type { ReportItem } from '../../types.ts';
import { ItemRow } from './ItemRow.tsx';
import type { RowContext } from './rows.ts';

const SHORT_LENGTH = 6;
const STEP = 20;

export function ItemList({ items, rows }: { items: ReportItem[]; rows: RowContext }) {
  const { t, say } = useTranslation();
  const [limit, setLimit] = useState(SHORT_LENGTH);
  const sharedReason = useMemo(() => findSharedReason(items), [items]);
  const hiddenCount = Math.max(items.length - limit, 0);
  const nextCount = Math.min(hiddenCount, STEP);

  return (
    <div className="items">
      {sharedReason && <p className="items__reason">{say(sharedReason, rows.areNamesHidden)}</p>}
      <ul>
        {items.slice(0, limit).map((item) => (
          <ItemRow key={item.id} item={item} rows={rows} isReasonKnown={sharedReason !== null} />
        ))}
      </ul>
      {items.length > SHORT_LENGTH && (
        <p className="items__more">
          {hiddenCount > 0 && (
            <button className="button button--link" type="button" onClick={() => setLimit(limit + nextCount)}>
              {t('list.showMore', { count: nextCount })}
            </button>
          )}
          {limit > SHORT_LENGTH && (
            <button className="button button--link" type="button" onClick={() => setLimit(SHORT_LENGTH)}>
              {t('list.showFewer')}
            </button>
          )}
        </p>
      )}
    </div>
  );
}
