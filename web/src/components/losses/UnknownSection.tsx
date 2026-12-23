import { CircleQuestionMark, PackageCheck } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { ItemsByPlace } from '../../lib/places.ts';
import { Section } from '../ui/Section.tsx';
import { ItemCard } from './ItemCard.tsx';
import { listOpen, type RowContext } from './rows.ts';

/** Data that only the user can judge. What is large waits for a tick, and the rest goes into the copy anyway. */
export function UnknownSection({ places, rows }: { places: ItemsByPlace; rows: RowContext }) {
  const { t } = useTranslation();
  const { unknown, small } = places;
  if (unknown.length + small.length === 0) return null;
  const checkedCount = listOpen(unknown, rows).filter(({ id }) => rows.selection.ids.has(id)).length;
  const isSaved = small.every(({ id }) => rows.saved.has(id));
  return (
    <Section title={t('unknown.title')} note={t('unknown.note')}>
      {unknown.length > 0 && (
        <ItemCard
          icon={CircleQuestionMark}
          tone="accent"
          title={t('unknown.cardTitle')}
          note={checkedCount > 0 ? t('unknown.ticked', { count: checkedCount }) : t('unknown.order')}
          items={unknown}
          rows={rows}
        />
      )}
      {small.length > 0 && (
        <ItemCard
          icon={PackageCheck}
          tone="accent"
          title={t('unknown.smallTitle')}
          note={t(isSaved ? 'item.saved' : 'unknown.smallNote')}
          isDone={isSaved}
          items={small}
          rows={rows}
        />
      )}
    </Section>
  );
}
