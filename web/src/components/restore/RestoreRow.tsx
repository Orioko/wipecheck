import { FolderInput, FolderOpen, ShieldAlert } from 'lucide-react';
import { useId, useRef } from 'react';
import { useAction } from '../../hooks/useAction.ts';
import type { Restore } from '../../hooks/useRestore.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { showRestored, showSaved } from '../../lib/backend.ts';
import { isSettled, stateOf, type RestoreState } from '../../lib/restore.ts';
import type { RestoreItem } from '../../types.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { FilePath } from '../ui/FilePath.tsx';
import { IconButton } from '../ui/IconButton.tsx';
import { RowAttention } from './RowAttention.tsx';
import { RowMark } from './RowMark.tsx';

/** The colour of the row, as in the report about losses. */
const SAVED: Record<RestoreState, 'no' | 'partly' | 'yes'> = {
  ready: 'no',
  attention: 'no',
  partly: 'partly',
  returned: 'yes',
  kept: 'yes',
};

const DAY_LENGTH = '2026-12-22'.length;

interface RestoreRowProps {
  item: RestoreItem;
  restore: Restore;
  areNamesHidden: boolean;
}

export function RestoreRow({ item, restore, areNamesHidden }: RestoreRowProps) {
  const { t, say, formatBytes, formatDate } = useTranslation();
  const { report, results, isBusy, moveItem } = restore;
  const row = useRef<HTMLLIElement>(null);
  const titleId = useId();
  const title = say(item.title, areNamesHidden && item.titleIsPrivate);
  const state = stateOf(item, results);
  const isDone = isSettled(state);
  const showing = useAction(() => (isDone ? showRestored(item.id) : showSaved(item.id)));
  const moving = useAction(() => moveItem(item.id));
  const canMove = item.isEncrypted && !isDone;
  const canShow = isDone ? !item.isSetting : !item.isEncrypted;
  const isEarlier = item.copiedAt.slice(0, DAY_LENGTH) !== report.copy.createdAt.slice(0, DAY_LENGTH);

  function describe(): string {
    if (state === 'kept') return t('restore.kept');
    if (state === 'partly') return t('restore.partly');
    if (isDone) return t('restore.returned');
    return item.sizeBytes > 0 ? formatBytes(item.sizeBytes) : '';
  }

  return (
    <li className="item" data-saved={SAVED[state]} ref={row} tabIndex={-1}>
      <label className="item__label">
        <span className="item__mark">
          <RowMark item={item} restore={restore} titleId={titleId} />
        </span>
        <span className="item__text">
          <span className="item__title" id={titleId}>
            {title}
            {item.sensitive && <ShieldAlert className="item__private" aria-label={t('item.private')} />}
          </span>
          {!item.isComplete && <span className="item__caution">{t('restore.incomplete')}</span>}
          {item.olderFiles > 0 && (
            <span className="item__detail">{t('restore.olderFiles', { count: item.olderFiles })}</span>
          )}
          {isEarlier && (
            <span className="item__detail">
              {t('restore.earlier', { date: formatDate(new Date(item.copiedAt)) })}
            </span>
          )}
          {!item.obstacle && item.path && <FilePath path={item.path} isHidden={areNamesHidden} />}
        </span>
      </label>
      <span className="item__size">{describe()}</span>
      {canMove && (
        <IconButton
          icon={FolderInput}
          label={t('restore.chooseFolder')}
          about={title}
          isDisabled={isBusy}
          onClick={() => moving.run()}
        />
      )}
      {canShow && (
        <IconButton
          icon={FolderOpen}
          label={t(isDone ? 'item.show' : 'restore.openSaved')}
          about={title}
          onClick={() => showing.run()}
        />
      )}
      {(state === 'attention' || results.get(item.id)?.failure) && (
        <RowAttention
          item={item}
          titleId={titleId}
          restore={restore}
          areNamesHidden={areNamesHidden}
          /* The pressed button goes away, and the keyboard must not lose its place. */
          onDecide={() => row.current?.focus()}
        />
      )}
      <ErrorNote error={showing.error ?? moving.error} isHidden={areNamesHidden} />
    </li>
  );
}
