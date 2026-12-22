import { FolderOpen, RefreshCw } from 'lucide-react';
import { useAction } from '../../hooks/useAction.ts';
import type { Restore } from '../../hooks/useRestore.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { showSaved } from '../../lib/backend.ts';
import type { RestoreItem } from '../../types.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { FileList } from '../ui/FileList.tsx';

interface RowAttentionProps {
  item: RestoreItem;
  restore: Restore;
  areNamesHidden: boolean;
  onDecide: () => void;
}

/** Why an item is not back yet, and what to do about it. */
export function RowAttention({ item, restore, areNamesHidden, onDecide }: RowAttentionProps) {
  const { t, say } = useTranslation();
  const { results, isBusy, replace, keep, checkAgain } = restore;
  const result = results.get(item.id);
  const checking = useAction(checkAgain);
  const opening = useAction(() => showSaved(item.id));

  function decide(action: (id: string) => void): void {
    onDecide();
    action(item.id);
  }

  return (
    <div className="attention">
      {result?.failure && (
        <>
          <p>{say(result.failure.message, areNamesHidden)}</p>
          <FileList {...result.failure} areNamesHidden={areNamesHidden} />
          {result.failure.isFinal && (
            <>
              <p className="attention__note">{t('restore.damagedNote')}</p>
              <div className="attention__buttons">
                <button className="button button--soft" type="button" onClick={() => opening.run()}>
                  <FolderOpen aria-hidden="true" />
                  {t('restore.openSaved')}
                </button>
              </div>
              <ErrorNote error={opening.error} isHidden={areNamesHidden} />
            </>
          )}
        </>
      )}
      {result?.different && (
        <>
          <p className="attention__question">{t('restore.different', { count: result.different.fileCount })}</p>
          <FileList {...result.different} areNamesHidden={areNamesHidden} />
          <p className="attention__note">{t('restore.replaceNote')}</p>
          <div className="attention__buttons">
            <button className="button button--soft" type="button" disabled={isBusy} onClick={() => decide(replace)}>
              {t('restore.replace')}
            </button>
            <button className="button button--soft" type="button" disabled={isBusy} onClick={() => decide(keep)}>
              {t('restore.keep')}
            </button>
          </div>
        </>
      )}
      {!result && item.obstacle && (
        <>
          <p>{say(item.obstacle, areNamesHidden)}</p>
          {item.obstacle.key !== 'placeUnknown' && (
            <div className="attention__buttons">
              <button className="button button--soft" type="button" disabled={isBusy} onClick={() => checking.run()}>
                <RefreshCw aria-hidden="true" />
                {t('restore.checkAgain')}
              </button>
            </div>
          )}
          <ErrorNote error={checking.error} isHidden={areNamesHidden} />
        </>
      )}
    </div>
  );
}
