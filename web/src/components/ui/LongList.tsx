import { useState, type ReactNode } from 'react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';

const SHORT_LENGTH = 6;

interface LongListProps<Item> {
  items: Item[];
  /** How many rows every press of the button adds. */
  step?: number;
  /** Stands under the last row as soon as no row is hidden. */
  after?: ReactNode;
  children: (item: Item) => ReactNode;
}

/** Shows the first rows and the others on request. */
export function LongList<Item>({ items, step = 20, after, children }: LongListProps<Item>) {
  const { t } = useTranslation();
  const [limit, setLimit] = useState(SHORT_LENGTH);
  const hiddenCount = Math.max(items.length - limit, 0);
  const nextCount = Math.min(hiddenCount, step);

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
      {hiddenCount === 0 && after}
    </>
  );
}
