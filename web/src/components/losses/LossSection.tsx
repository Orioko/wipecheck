import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { groupByCategory } from '../../lib/categories.ts';
import type { ReportItem } from '../../types.ts';
import { Section } from '../ui/Section.tsx';
import { CategoryCard } from './CategoryCard.tsx';
import type { RowContext } from './rows.ts';

interface LossSectionProps {
  items: ReportItem[];
  rows: RowContext;
  /** Whatever can be copied is in the copy. */
  isSaved: boolean;
}

export function LossSection({ items, rows, isSaved }: LossSectionProps) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  return (
    <Section
      title={t(isSaved ? 'losses.savedTitle' : 'losses.title')}
      note={t(isSaved ? 'losses.savedNote' : 'losses.note')}
    >
      {groupByCategory(items).map((group) => (
        <CategoryCard key={group.id} group={group} rows={rows} />
      ))}
    </Section>
  );
}
