import { ArchiveRestore, TriangleAlert } from 'lucide-react';
import { useAction } from '../../hooks/useAction.ts';
import type { Restore } from '../../hooks/useRestore.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { showPart } from '../../lib/motion.ts';
import { canPutBack } from '../../lib/restore.ts';
import { totalBytes } from '../../lib/totalBytes.ts';
import { CopyProgress } from '../copy/CopyProgress.tsx';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { IconTile } from '../ui/IconTile.tsx';
import { SUMMARY } from './RestoreSummary.tsx';

/** Stays at the bottom of the window until there is nothing left to put back. */
export function RestoreDock({ restore, areNamesHidden }: { restore: Restore; areNamesHidden: boolean }) {
  const { t, say, formatBytes, formatList } = useTranslation();
  const { report, results, run, pending, isBusy, isInstalling } = restore;
  const isMoving = run.status === 'copying' || run.status === 'stopping';
  const openApps = [...new Set(pending.flatMap((item) => item.openApp ?? []))];
  const checking = useAction(restore.checkAgain);
  const isEmpty = pending.length === 0;
  const isOver = !report.items.some((item) => canPutBack(item, results));
  if (isOver && !isMoving && run.status !== 'failed') return null;

  function start(): void {
    restore.start();
    showPart(SUMMARY);
  }

  function describePending(): string {
    if (isEmpty) return t('backup.nothing');
    const items = t('backup.items', { count: pending.length });
    return t('restore.ready', { items, size: formatBytes(totalBytes(pending)) });
  }

  return (
    <aside className="dock">
      <div className="dock__panel" key={isMoving ? 'copying' : run.status}>
        {(run.status === 'copying' || run.status === 'stopping') && (
          <CopyProgress
            state={run}
            title={
              run.label ? t('restore.moving', { label: say(run.label, areNamesHidden) }) : t('restore.checking')
            }
            name={t('restore.progress')}
            onStop={restore.stop}
          />
        )}
        {run.status === 'failed' && (
          <div className="dock__row" role="alert">
            <IconTile icon={TriangleAlert} tone="risk" />
            <p className="dock__text dock__warning">{say(run.message, areNamesHidden)}</p>
          </div>
        )}
        {!isMoving && (
          <div className="dock__row">
            <IconTile icon={ArchiveRestore} tone="accent" />
            <div className="dock__text">
              <p className="dock__title">{describePending()}</p>
              {run.status === 'finished' && run.isStopped && <p role="status">{t('restore.stopped')}</p>}
              {isInstalling && <p>{t('restore.afterInstall')}</p>}
              {openApps.length > 0 && (
                <p className="dock__caution">
                  {t('restore.closeFirst', { names: formatList(openApps) })}
                  <button className="button button--link" type="button" disabled={isBusy} onClick={() => checking.run()}>
                    {t('restore.checkAgain')}
                  </button>
                </p>
              )}
            </div>
            <button className="button" type="button" disabled={isEmpty || isBusy} onClick={start}>
              {t('restore.start')}
            </button>
          </div>
        )}
        <ErrorNote error={checking.error} isHidden={areNamesHidden} />
      </div>
    </aside>
  );
}
