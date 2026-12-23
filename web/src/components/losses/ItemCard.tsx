import type { LucideIcon } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { ReportItem } from '../../types.ts';
import { CardTotals } from '../ui/CardTotals.tsx';
import { Expander } from '../ui/Expander.tsx';
import { GroupCheckbox } from '../ui/GroupCheckbox.tsx';
import type { Tone } from '../ui/IconTile.tsx';
import { ItemList } from './ItemList.tsx';
import { listOpen, type RowContext } from './rows.ts';

interface ItemCardProps {
  icon: LucideIcon;
  tone: Tone;
  title: string;
  note: string;
  items: ReportItem[];
  rows: RowContext;
  isDone?: boolean;
}

/** A closed group of rows. One checkbox takes all of them, and one button leaves out what has no tick. */
export function ItemCard({ icon, tone, title, note, items, rows, isDone }: ItemCardProps) {
  const { t } = useTranslation();
  const { selection, notNeeded, isBusy } = rows;
  const open = listOpen(items, rows);
  const unticked = open.filter(({ id }) => !selection.ids.has(id));

  return (
    <Expander
      icon={icon}
      tone={tone}
      title={title}
      note={note}
      isDone={isDone}
      aside={<CardTotals items={items} />}
      lead={
        open.length > 0 && (
          <GroupCheckbox
            label={t('losses.include', { name: title })}
            checkedCount={open.length - unticked.length}
            count={open.length}
            isDisabled={isBusy}
            onChange={(isChecked) => selection.toggle(open.map(({ id }) => id), isChecked)}
          />
        )
      }
    >
      <ItemList
        items={items}
        rows={rows}
        after={
          unticked.length > 0 && (
            <p className="items__rest">
              <button
                className="button button--link"
                type="button"
                disabled={isBusy}
                onClick={() => notNeeded.leaveOut(unticked)}
              >
                {t('item.leaveOutRest', { count: unticked.length })}
              </button>
            </p>
          )
        }
      />
    </Expander>
  );
}
