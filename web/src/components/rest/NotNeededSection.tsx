import { ArchiveX } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { ReportItem } from '../../types.ts';
import { ItemList } from '../losses/ItemList.tsx';
import type { RowContext } from '../losses/rows.ts';
import { CardTotals } from '../ui/CardTotals.tsx';
import { Expander } from '../ui/Expander.tsx';

/** Would be lost, and the user has decided that this is fine. */
export function NotNeededSection({ items, rows }: { items: ReportItem[]; rows: RowContext }) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  return (
    <section className="section cards" aria-label={t('notNeeded.title')}>
      <Expander
        icon={ArchiveX}
        tone="quiet"
        title={t('notNeeded.title')}
        note={t('notNeeded.note')}
        aside={<CardTotals items={items} />}
      >
        <ItemList items={items} rows={rows} />
        <p className="items__rest">
          <button
            className="button button--link"
            type="button"
            disabled={rows.isBusy}
            onClick={() => rows.notNeeded.takeBack(items)}
          >
            {t('notNeeded.allBack')}
          </button>
        </p>
      </Expander>
    </section>
  );
}
