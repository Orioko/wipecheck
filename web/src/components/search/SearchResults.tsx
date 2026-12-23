import { useRef } from 'react';
import { useHighlight } from '../../hooks/useHighlight.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { explainPlace, SAFE_PLACES } from '../../lib/placeNotes.ts';
import type { ItemsByPlace } from '../../lib/places.ts';
import { findItems } from '../../lib/search.ts';
import { listUnchecked } from '../../lib/unchecked.ts';
import type { ReportItem, ScanReport } from '../../types.ts';
import { ItemList } from '../losses/ItemList.tsx';
import type { RowContext } from '../losses/rows.ts';
import { UncheckedRows } from '../rest/UncheckedRows.tsx';
import { FoundGroup } from './FoundGroup.tsx';

/** The texts of a row that the search looks through. */
const SEARCHED = '.item__title, .path';

export interface SearchResultsProps {
  query: string;
  places: ItemsByPlace;
  report: ScanReport;
  rows: RowContext;
  /** Whatever can be copied is in the copy. */
  isSaved: boolean;
}

/** Says of everything that fits what would happen to it. */
export function SearchResults({ query, places, report, rows, isSaved }: SearchResultsProps) {
  const { t, say, formatList } = useTranslation();
  const results = useRef<HTMLDivElement>(null);
  useHighlight(results, SEARCHED, query);
  const textsOf = (item: ReportItem) => [say(item.title), item.path, t(`category.${item.category}`)];
  const groups = [
    { id: 'lost', title: t(isSaved ? 'losses.savedTitle' : 'losses.title'), note: null, items: places.lost },
    { id: 'unknown', title: t('unknown.title'), note: t('unknown.note'), items: [...places.unknown, ...places.small] },
    ...SAFE_PLACES.map((place) => ({
      id: place,
      title: t(`place.${place}`),
      note: t(explainPlace(place, places, report).note, { drives: formatList(report.unknownDisks) }),
      items: places[place],
    })),
    { id: 'notNeeded', title: t('notNeeded.title'), note: t('notNeeded.note'), items: places.notNeeded },
  ];
  const found = groups
    .map((group) => ({ ...group, items: findItems(group.items, query, textsOf) }))
    .filter(({ items }) => items.length > 0);
  const unchecked = findItems(listUnchecked(report), query, ({ path }) => [path]);
  const count = found.reduce((sum, { items }) => sum + items.length, unchecked.length);

  return (
    <div className="results" ref={results}>
      <p className="dialog__note" role="status">
        {query.trim() !== '' && (count > 0 ? t('backup.items', { count }) : t('search.nothing'))}
      </p>
      {found.map(({ id, title, note, items }) => (
        <FoundGroup key={id} title={title} note={note}>
          <ItemList key={query} items={items} rows={rows} />
        </FoundGroup>
      ))}
      {unchecked.length > 0 && (
        <FoundGroup title={t('unchecked.title')} note={t('unchecked.note')}>
          <UncheckedRows places={unchecked} areNamesHidden={rows.areNamesHidden} />
        </FoundGroup>
      )}
    </div>
  );
}
