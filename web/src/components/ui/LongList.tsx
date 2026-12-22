import { useState, type ReactNode } from 'react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';

const SHORT_LENGTH = 6;
const STEP = 20;

interface LongListProps<Item> {
  items: Item[];
  children: (item: Item) => ReactNode;
}

/** Shows the first rows and the others on request. */
export function LongList<Item>({ items, children }: LongListProps<Item>) {
  const { t } = useTranslation();
  const [limit, setLimit] = useState(SHORT_LENGTH);
  const hiddenCount = Math.max(items.length - limit, 0);
  const nextCount = Math.min(hiddenCount, STEP);

  return (
    <>
      <ul>{items.slice(0, limit).map(children)}</ul>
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
    </>
  );
}
