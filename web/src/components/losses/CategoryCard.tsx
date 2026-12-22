import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { CategoryGroup } from '../../lib/categories.ts';
import { CATEGORY_ICONS } from '../../lib/icons.ts';
import { toneOf } from '../../lib/tones.ts';
import { CardTotals } from '../ui/CardTotals.tsx';
import { Expander } from '../ui/Expander.tsx';
import { GroupCheckbox } from '../ui/GroupCheckbox.tsx';
import { ItemList } from './ItemList.tsx';
import { cardStateOf, leftByHand, type RowContext } from './rows.ts';

export function CategoryCard({ group, rows }: { group: CategoryGroup; rows: RowContext }) {
  const { t } = useTranslation();
  const { selection, saved, isBusy } = rows;
  const name = t(`category.${group.id}`);
  const ids = group.items.filter((item) => item.canCopy && !saved.has(item.id)).map((item) => item.id);
  const state = cardStateOf(group.items, rows);
  const byHand = leftByHand(group.items, rows);

  function describe(): string {
    if (state === 'yes') return t('item.saved');
    if (state === 'partly' && byHand > 0) return t('losses.byHand', { count: byHand });
    return t(`categoryNote.${group.id}`);
  }

  return (
    <Expander
      icon={CATEGORY_ICONS[group.id]}
      tone={state === 'partly' ? 'caution' : toneOf(group.id)}
      title={name}
      note={describe()}
      isDone={state === 'yes'}
      aside={<CardTotals items={group.items} />}
      lead={
        ids.length > 0 && (
          <GroupCheckbox
            label={t('losses.include', { name })}
            checkedCount={ids.filter((id) => selection.ids.has(id)).length}
            count={ids.length}
            isDisabled={isBusy}
            onChange={(isChecked) => selection.toggle(ids, isChecked)}
          />
        )
      }
    >
      <ItemList items={group.items} rows={rows} />
    </Expander>
  );
}
