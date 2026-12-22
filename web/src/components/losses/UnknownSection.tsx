import { CircleQuestionMark } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { ReportItem } from '../../types.ts';
import { CardTotals } from '../ui/CardTotals.tsx';
import { Expander } from '../ui/Expander.tsx';
import { Section } from '../ui/Section.tsx';
import { ItemList } from './ItemList.tsx';
import type { RowContext } from './rows.ts';

/** There can be more than a hundred, and the user has to see them all. */
const STEP = 100;

/** Data that only the user can judge. Nothing of it is ticked until the user does it. */
export function UnknownSection({ items, rows }: { items: ReportItem[]; rows: RowContext }) {
  const { t } = useTranslation();
  const { selection, saved } = rows;
  if (items.length === 0) return null;
  const checkedCount = items.filter(({ id }) => selection.ids.has(id) && !saved.has(id)).length;
  return (
    <Section title={t('unknown.title')} note={t('unknown.note')}>
      <Expander
        icon={CircleQuestionMark}
        tone="accent"
        title={t('unknown.cardTitle')}
        note={checkedCount > 0 ? t('unknown.ticked', { count: checkedCount }) : t('unknown.order')}
        aside={<CardTotals items={items} />}
      >
        <ItemList items={items} rows={rows} step={STEP} />
      </Expander>
    </Section>
  );
}
