import { FolderOpen, ShieldAlert } from 'lucide-react';
import { useId } from 'react';
import { useAction } from '../../hooks/useAction.ts';
import type { MessageKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { showItem } from '../../lib/backend.ts';
import type { ReportItem } from '../../types.ts';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { FilePath } from '../ui/FilePath.tsx';
import { IconButton } from '../ui/IconButton.tsx';
import { NeedButton } from './NeedButton.tsx';
import { savedStateOf, type RowContext, type SavedState } from './rows.ts';

interface ItemRowProps {
  item: ReportItem;
  rows: RowContext;
  /** The list has already given the reason. */
  isReasonKnown: boolean;
}

/** Hints that explain one row. The others became tasks. */
const ROW_HINTS = new Set<MessageKey>(['oldBranchesHint', 'obsidianSyncHint']);

export function ItemRow({ item, rows, isReasonKnown }: ItemRowProps) {
  const { t, say, formatBytes, formatDay } = useTranslation();
  const { selection, notNeeded, isBusy, areNamesHidden } = rows;
  const showing = useAction(() => showItem(item.id));
  const [titleId, reasonId, detailId, noteId, sizeId] = [useId(), useId(), useId(), useId(), useId()];
  const title = say(item.title, areNamesHidden && item.titleIsPrivate);
  const state = savedStateOf(item.id, rows);
  const canTick = state === 'no' && item.canCopy && !notNeeded.decided.has(item.id);
  const needsTrust = item.manualStep?.key === 'trustRepoHint';
  const hint = item.manualStep && ROW_HINTS.has(item.manualStep.key) ? item.manualStep : null;
  const size = item.sizeBytes === null ? null : formatBytes(item.sizeBytes);
  const result: Record<SavedState, string | null> = { no: size, partly: t('item.bookmarksOnly'), yes: t('item.saved') };

  function describeCopy(): string | null {
    if (state !== 'no') return null;
    if (rows.damaged.has(item.id)) return t('item.damaged');
    const count = rows.changed.get(item.id);
    if (count === undefined) return null;
    return item.path ? t('item.changedFiles', { count }) : t('item.changedSettings');
  }
  const copyNote = describeCopy();

  return (
    <li className="item" data-item={item.id} data-saved={state} tabIndex={-1}>
      <label className="item__label">
        <span className="item__mark">
          {state !== 'no' && <DrawnCheck />}
          {canTick && (
            <input
              className="checkbox"
              type="checkbox"
              aria-labelledby={titleId}
              aria-describedby={`${reasonId} ${detailId} ${noteId} ${sizeId}`}
              checked={selection.ids.has(item.id)}
              disabled={isBusy}
              onChange={(event) => selection.toggle([item.id], event.target.checked)}
            />
          )}
        </span>
        <span className="item__text">
          <span className="item__title" id={titleId}>
            {title}
            {item.sensitive && <ShieldAlert className="item__private" aria-label={t('item.private')} />}
          </span>
          {!isReasonKnown && <span id={reasonId}>{say(item.reason, areNamesHidden)}</span>}
          {item.detail && !needsTrust && <span className="item__detail">{say(item.detail, areNamesHidden)}</span>}
          {/* Tells whether the user still works with a program that Wipecheck does not know. */}
          {item.fate === 'unknown' && item.changedAt && (
            <span className="item__detail" id={detailId}>{t('item.changed', { date: formatDay(new Date(item.changedAt)) })}</span>
          )}
          {copyNote && (
            <span className="item__caution" id={noteId}>
              {copyNote}
            </span>
          )}
          {hint && <span className="item__detail">{say(hint, areNamesHidden)}</span>}
          {/* Names say enough here, and the paths are almost the same. */}
          {item.path && item.fate !== 'unknown' && <FilePath path={item.path} isHidden={areNamesHidden} />}
        </span>
      </label>
      <span className="item__size" id={sizeId}>{result[state]}</span>
      {item.path && <IconButton icon={FolderOpen} label={t('item.show')} about={title} onClick={showing.run} />}
      <NeedButton item={item} title={title} rows={rows} />
      <ErrorNote error={showing.error} isHidden={areNamesHidden} />
    </li>
  );
}
