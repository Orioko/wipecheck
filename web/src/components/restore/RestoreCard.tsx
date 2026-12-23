import type { Restore } from '../../hooks/useRestore.ts';
import type { InterfaceKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { CategoryGroup } from '../../lib/categories.ts';
import { CATEGORY_ICONS } from '../../lib/icons.ts';
import { canPutBack, isSettled, stateOf } from '../../lib/restore.ts';
import type { Category, RestoreItem } from '../../types.ts';
import { CardTotals } from '../ui/CardTotals.tsx';
import { Expander } from '../ui/Expander.tsx';
import { GroupCheckbox } from '../ui/GroupCheckbox.tsx';
import { LongList } from '../ui/LongList.tsx';
import { RestoreRow } from './RestoreRow.tsx';

/** What to do after the files are back. */
const NEXT: Partial<Record<Category, InterfaceKey>> = {
  code: 'restore.next.code',
  notes: 'restore.next.notes',
  browsers: 'restore.next.browsers',
  games: 'restore.next.games',
  settings: 'restore.next.settings',
};

export const cardId = (category: Category) => `restore-${category}`;

interface RestoreCardProps {
  group: CategoryGroup<RestoreItem>;
  restore: Restore;
  areNamesHidden: boolean;
}

export function RestoreCard({ group, restore, areNamesHidden }: RestoreCardProps) {
  const { t } = useTranslation();
  const { results, unticked, isBusy, tick } = restore;
  const name = t(`category.${group.id}`);
  const states = group.items.map((item) => stateOf(item, results));
  const waiting = states.filter((state) => state === 'attention').length;
  const isDone = states.every((state) => state === 'returned' || state === 'kept');
  const ids = group.items.filter((item) => canPutBack(item, results)).map((item) => item.id);
  const next = NEXT[group.id];
  const isFirst = (item: RestoreItem) => stateOf(item, results) === 'attention';
  const items = [...group.items.filter(isFirst), ...group.items.filter((item) => !isFirst(item))];

  function describe(): string | undefined {
    if (waiting > 0) return t('restore.waits', { count: waiting });
    if (!states.every(isSettled)) return undefined;
    if (states.includes('partly')) return t('restore.copyEmptied');
    return next ? t(next) : t('restore.returned');
  }

  return (
    <Expander
      id={cardId(group.id)}
      needsUser={waiting > 0}
      icon={CATEGORY_ICONS[group.id]}
      tone={waiting > 0 || states.includes('partly') ? 'caution' : 'accent'}
      title={name}
      note={describe()}
      isDone={isDone}
      aside={<CardTotals items={group.items} />}
      lead={
        ids.length > 0 && (
          <GroupCheckbox
            label={t('restore.include', { name })}
            checkedCount={ids.filter((id) => !unticked.has(id)).length}
            count={ids.length}
            isDisabled={isBusy}
            onChange={(isTicked) => tick(ids, isTicked)}
          />
        )
      }
    >
      <div className="items">
        <LongList items={items}>
          {(item) => <RestoreRow key={item.id} item={item} restore={restore} areNamesHidden={areNamesHidden} />}
        </LongList>
      </div>
    </Expander>
  );
}
