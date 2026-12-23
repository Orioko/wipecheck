import { FolderInput, FolderOpen, RefreshCw } from 'lucide-react';
import { useAction } from '../../hooks/useAction.ts';
import type { Restore } from '../../hooks/useRestore.ts';
import type { MessageKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { showSaved } from '../../lib/backend.ts';
import type { RestoreItem } from '../../types.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { FileList } from '../ui/FileList.tsx';

/** Settings that this program never writes itself. */
const BY_HAND = new Set<MessageKey>(['tasksByHand', 'hostsByHand']);

interface RowAttentionProps {
  item: RestoreItem;
  titleId: string;
  restore: Restore;
  areNamesHidden: boolean;
  onDecide: () => void;
}

/** Why an item is not back yet, and what to do about it. */
export function RowAttention({ item, titleId, restore, areNamesHidden, onDecide }: RowAttentionProps) {
  const { t, say } = useTranslation();
  const { results, isBusy, replace, keep, checkAgain, moveItem } = restore;
  const result = results.get(item.id);
  const isByHand = item.obstacle !== null && BY_HAND.has(item.obstacle.key);
  const checking = useAction(checkAgain);
  const moving = useAction(() => moveItem(item.id));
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
          {result.failure.isFinal && item.isEncrypted && (
            <p className="attention__note">{t('restore.damagedLockedNote')}</p>
          )}
          {result.failure.isFinal && !item.isEncrypted && (
            <>
              <p className="attention__note">{t('restore.damagedNote')}</p>
              <div className="attention__buttons" role="group" aria-labelledby={titleId}>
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
          <p className="attention__question">
            {item.isSetting
              ? t('restore.differentSettings')
              : t('restore.different', { count: result.different.fileCount })}
          </p>
          <FileList {...result.different} areNamesHidden={areNamesHidden} />
          <p className="attention__note">{t(item.isSetting ? 'restore.replaceSettingsNote' : 'restore.replaceNote')}</p>
          <div className="attention__buttons" role="group" aria-labelledby={titleId}>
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
          <div className="attention__buttons" role="group" aria-labelledby={titleId}>
            {!isByHand && item.obstacle.key !== 'placeUnknown' && (
              <button className="button button--soft" type="button" disabled={isBusy} onClick={() => checking.run()}>
                {checking.isRunning ? <span className="spinner" aria-hidden="true" /> : <RefreshCw aria-hidden="true" />}
                {t('restore.checkAgain')}
              </button>
            )}
            <button className="button button--soft" type="button" disabled={isBusy} onClick={() => moving.run()}>
              <FolderInput aria-hidden="true" />
              {t(isByHand ? 'restore.pickFolder' : 'restore.chooseFolder')}
            </button>
          </div>
          <ErrorNote error={checking.error ?? moving.error} isHidden={areNamesHidden} />
        </>
      )}
    </div>
  );
}
