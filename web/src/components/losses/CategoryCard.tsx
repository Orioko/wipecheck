import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { CategoryGroup } from '../../lib/categories.ts';
import { CATEGORY_ICONS } from '../../lib/icons.ts';
import { toneOf } from '../../lib/tones.ts';
import { CardTotals } from '../ui/CardTotals.tsx';
import { Expander } from '../ui/Expander.tsx';
import { GroupCheckbox } from '../ui/GroupCheckbox.tsx';
import { ItemList } from './ItemList.tsx';
import { savedStateOf, type RowContext } from './rows.ts';

export function CategoryCard({ group, rows }: { group: CategoryGroup; rows: RowContext }) {
  const { t } = useTranslation();
  const { selection, saved, isBusy } = rows;
  const name = t(`category.${group.id}`);
  const ids = group.items.filter((item) => item.canCopy && !saved.has(item.id)).map((item) => item.id);
  const states = group.items.map((item) => savedStateOf(item.id, rows));
  const isDone = states.every((state) => state === 'yes');
  const isIncomplete = !states.includes('no') && !isDone;

  return (
    <Expander
      icon={CATEGORY_ICONS[group.id]}
      tone={isIncomplete ? 'caution' : toneOf(group.id)}
      title={name}
      note={isDone ? t('item.saved') : t(`categoryNote.${group.id}`)}
      isDone={isDone}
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
