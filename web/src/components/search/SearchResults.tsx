import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { explainPlace, SAFE_PLACES } from '../../lib/placeNotes.ts';
import type { ItemsByPlace } from '../../lib/places.ts';
import { findItems } from '../../lib/search.ts';
import type { ReportItem, ScanReport } from '../../types.ts';
import { ItemList } from '../losses/ItemList.tsx';
import type { RowContext } from '../losses/rows.ts';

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
  const textsOf = (item: ReportItem) => [say(item.title), item.path, t(`category.${item.category}`)];
  const groups = [
    { id: 'lost', title: t(isSaved ? 'losses.savedTitle' : 'losses.title'), note: null, items: places.lost },
    { id: 'unknown', title: t('unknown.title'), note: t('unknown.note'), items: places.unknown },
    ...SAFE_PLACES.map((place) => ({
      id: place,
      title: t(`place.${place}`),
      note: t(explainPlace(place, places, report).note, { drives: formatList(report.unknownDisks) }),
      items: places[place],
    })),
  ];
  const found = groups
    .map((group) => ({ ...group, items: findItems(group.items, query, textsOf) }))
    .filter(({ items }) => items.length > 0);
  const count = found.reduce((sum, { items }) => sum + items.length, 0);

  return (
    <>
      <p className="dialog__note" role="status">
        {query.trim() !== '' && (count > 0 ? t('backup.items', { count }) : t('search.nothing'))}
      </p>
      {found.map(({ id, title, note, items }) => (
        <section className="found" key={id}>
          <h3>{title}</h3>
          {note && <p className="dialog__note">{note}</p>}
          <div className="card">
            <ItemList key={query} items={items} rows={rows} />
          </div>
        </section>
      ))}
    </>
  );
}
