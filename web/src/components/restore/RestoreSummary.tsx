import { ArchiveRestore, ArrowDown } from 'lucide-react';
import { useFocusOnMount } from '../../hooks/useFocusOnMount.ts';
import { useMood } from '../../hooks/useMood.ts';
import type { Restore } from '../../hooks/useRestore.ts';
import { useSmoothNumber } from '../../hooks/useSmoothNumber.ts';
import type { InterfaceKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { openCopyFolder } from '../../lib/backend.ts';
import { showPart } from '../../lib/motion.ts';
import { describeRestore, type RestoreStage } from '../../lib/restoreProgress.ts';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';
import { FolderRow } from '../ui/FolderRow.tsx';
import { Ring } from '../ui/Ring.tsx';
import { cardId } from './RestoreCard.tsx';

export const SUMMARY = 'restore-summary';

const TEXTS: Record<RestoreStage, { title: InterfaceKey; note: InterfaceKey }> = {
  asking: { title: 'restore.title', note: 'restore.about' },
  working: { title: 'restore.working', note: 'restore.workingNote' },
  waiting: { title: 'restore.someLeft', note: 'restore.someLeftNote' },
  stopped: { title: 'restore.someLeft', note: 'restore.restNote' },
  ticked: { title: 'restore.tickedBack', note: 'restore.restNote' },
  settled: { title: 'restore.settled', note: 'restore.settledNote' },
  emptied: { title: 'restore.copyEmptied', note: 'restore.allBackNote' },
  complete: { title: 'restore.allBack', note: 'restore.allBackNote' },
};

/** Says what will happen, what happens now or what came out of it. */
export function RestoreSummary({ restore, areNamesHidden }: { restore: Restore; areNamesHidden: boolean }) {
  const { t, formatDate } = useTranslation();
  const { run, report } = restore;
  const { stage, done, total, waitingIn, kept, lacking } = describeRestore(restore);
  const texts = TEXTS[stage];
  const isComplete = stage === 'complete';
  const isCounted = stage === 'waiting' || stage === 'stopped';
  const bytes = 'copiedBytes' in run ? run.copiedBytes / Math.max(run.totalBytes, 1) : null;
  const share = useSmoothNumber(bytes ?? done / Math.max(total, 1));
  const heading = useFocusOnMount<HTMLHeadingElement>();
  useMood(isComplete ? 'safe' : 'calm');

  function renderCenter() {
    if (isCounted) {
      return (
        <p className="summary__steps">
          <b>
            {done}/{total}
          </b>
        </p>
      );
    }
    if (stage === 'asking' || stage === 'working') return <ArchiveRestore className="intro__drive" aria-hidden="true" />;
    return <DrawnCheck />;
  }

  return (
    <section className="summary" id={SUMMARY} tabIndex={-1}>
      <Ring
        value={stage === 'asking' ? 0 : share}
        size="medium"
        tone={isComplete ? 'safe' : 'accent'}
        segments={isCounted ? total : 1}
        isSearching={stage === 'working'}
        isShared
      >
        {renderCenter()}
      </Ring>
      <div className="summary__text">
        <h1 ref={heading} tabIndex={-1} aria-live="polite">
          {t(texts.title, { done, total })}
        </h1>
        <p>{t(texts.note, { count: kept })}</p>
        {lacking > 0 && stage !== 'working' && (
          <p className="summary__caution">{t('restore.lacking', { count: lacking })}</p>
        )}
        {stage === 'waiting' && waitingIn && (
          <button className="button button--soft" type="button" onClick={() => showPart(cardId(waitingIn))}>
            <ArrowDown aria-hidden="true" />
            {t('restore.showLeft')}
          </button>
        )}
        <p className="summary__source">{t('restore.copyOf', { date: formatDate(new Date(report.copy.createdAt)) })}</p>
        <ul className="folders">
          <FolderRow path={report.copy.folder} areNamesHidden={areNamesHidden} onOpen={openCopyFolder} />
        </ul>
      </div>
    </section>
  );
}
