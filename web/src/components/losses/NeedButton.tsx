import { CircleMinus, Undo2 } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { ReportItem } from '../../types.ts';
import { IconButton } from '../ui/IconButton.tsx';
import type { RowContext } from './rows.ts';

/** Takes one row out of the report, or puts it back. */
export function NeedButton({ item, title, rows }: { item: ReportItem; title: string; rows: RowContext }) {
  const { t } = useTranslation();
  const { notNeeded, saved, isBusy } = rows;
  const shared = { about: title, isDisabled: isBusy, className: 'item__need' };
  if (notNeeded.decided.has(item.id)) {
    return <IconButton {...shared} icon={Undo2} label={t('item.neededAgain')} onClick={() => notNeeded.takeBack([item])} />;
  }
  if (!notNeeded.open.has(item.id)) return null;
  /* What is in the copy keeps the place of the button, so the rows stay in line. */
  if (saved.has(item.id)) return <span className="icon-button item__need" aria-hidden="true" />;
  return (
    <IconButton {...shared} icon={CircleMinus} label={t('item.notNeeded')} onClick={() => notNeeded.leaveOut([item])} />
  );
}
