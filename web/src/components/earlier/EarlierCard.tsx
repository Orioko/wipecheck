import { History, LockKeyhole, ShieldCheck } from 'lucide-react';
import { useEffect, useId, useRef, useState } from 'react';
import type { LastCopy } from '../../hooks/useLastCopy.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { ComparisonCounts } from '../../lib/comparison.ts';
import { bringIntoSight } from '../../lib/motion.ts';
import type { Comparison } from '../../types.ts';
import { CopyProgress } from '../copy/CopyProgress.tsx';
import { UnlockDialog } from '../password/UnlockDialog.tsx';
import { FilePath } from '../ui/FilePath.tsx';
import { IconTile } from '../ui/IconTile.tsx';
import { CheckResult } from './CheckResult.tsx';
import { CountList } from './CountList.tsx';

interface EarlierCardProps {
  comparison: Comparison;
  lastCopy: LastCopy;
  counts: ComparisonCounts;
  /** The top of the page names the folder already. */
  isFolderKnown: boolean;
  isBusy: boolean;
  areNamesHidden: boolean;
}

/** How this PC stands to the copy that was made before the scan. */
export function EarlierCard(props: EarlierCardProps) {
  const { comparison, lastCopy, counts, isFolderKnown, isBusy, areNamesHidden } = props;
  const { t, formatDate } = useTranslation();
  const { check, unlock } = lastCopy;
  const { run } = check;
  const titleId = useId();
  const [isAsking, setIsAsking] = useState(false);
  const card = useRef<HTMLElement>(null);
  const isGood = run.status === 'finished' && !run.result.cancelled && run.result.badCount === 0;
  const canCheck = comparison.folders.length > 0 && !isGood;
  const isUpToDate = counts.changed + counts.damaged + counts.missing === 0;
  const needsPassword = comparison.isLocked && counts.changed > 0;

  async function handleUnlock(password: string): Promise<void> {
    await unlock(password);
    setIsAsking(false);
    card.current?.focus();
  }

  /* The pressed button goes away, and the keyboard must not lose its place. */
  function handleCheck(): void {
    card.current?.focus({ preventScroll: true });
    check.start();
  }

  useEffect(() => {
    if (run.status !== 'idle') bringIntoSight(card.current);
  }, [run.status]);

  return (
    <section className="card earlier" id="earlier" ref={card} tabIndex={-1} aria-labelledby={titleId}>
      <div className="note">
        <IconTile icon={History} tone={isUpToDate ? 'safe' : 'caution'} />
        <div className="note__text">
          <h2 className="expander__title" id={titleId}>
            {t('earlier.title', { date: formatDate(new Date(comparison.createdAt)) })}
          </h2>
          {!isFolderKnown && <FilePath path={comparison.folder} isHidden={areNamesHidden} />}
          <CountList counts={counts} />
          {needsPassword && <p className="expander__note">{t('earlier.locked')}</p>}
          <div className="check-result" role="status">
            <CheckResult run={run} areNamesHidden={areNamesHidden} />
          </div>
          {!check.isBusy && (needsPassword || canCheck) && (
            <div className="earlier__buttons">
              {needsPassword && (
                <button
                  className="button button--soft"
                  type="button"
                  disabled={isBusy}
                  onClick={() => setIsAsking(true)}
                >
                  <LockKeyhole aria-hidden="true" />
                  {t('password.enter')}
                </button>
              )}
              {canCheck && (
                <button className="button button--soft" type="button" disabled={isBusy} onClick={handleCheck}>
                  <ShieldCheck aria-hidden="true" />
                  {t(run.status === 'idle' ? 'earlier.check' : 'restore.checkAgain')}
                </button>
              )}
            </div>
          )}
        </div>
      </div>
      {(run.status === 'copying' || run.status === 'stopping') && (
        <CopyProgress state={run} title={t('earlier.checking')} name={t('earlier.checking')} onStop={check.stop} />
      )}
      <UnlockDialog
        isOpen={isAsking}
        onClose={() => setIsAsking(false)}
        onUnlock={handleUnlock}
        areNamesHidden={areNamesHidden}
      />
    </section>
  );
}
