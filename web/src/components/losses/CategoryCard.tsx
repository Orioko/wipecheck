import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { CategoryGroup } from '../../lib/categories.ts';
import { CATEGORY_ICONS } from '../../lib/icons.ts';
import { toneOf } from '../../lib/tones.ts';
import { ItemCard } from './ItemCard.tsx';
import { cardStateOf, leftByHand, type RowContext } from './rows.ts';

export function CategoryCard({ group: { id, items }, rows }: { group: CategoryGroup; rows: RowContext }) {
  const { t } = useTranslation();
  const state = cardStateOf(items, rows);
  const byHand = leftByHand(items, rows);

  function describe(): string {
    if (state === 'yes') return t('item.saved');
    if (state === 'partly' && byHand > 0) return t('losses.byHand', { count: byHand });
    return t(`categoryNote.${id}`);
  }

  return (
    <ItemCard
      icon={CATEGORY_ICONS[id]}
      tone={state === 'partly' ? 'caution' : toneOf(id)}
      title={t(`category.${id}`)}
      note={describe()}
      isDone={state === 'yes'}
      items={items}
      rows={rows}
    />
  );
}
