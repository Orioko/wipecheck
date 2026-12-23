import { useFocusOnMount } from '../../hooks/useFocusOnMount.ts';
import { useMood } from '../../hooks/useMood.ts';
import { useSmoothNumber } from '../../hooks/useSmoothNumber.ts';
import { Phrase } from '../../i18n/Phrase.tsx';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { Copy } from '../../lib/copy.ts';
import type { Scenario } from '../../lib/places.ts';
import type { ReportProgress } from '../../lib/reportProgress.ts';
import { describeLosses } from '../../lib/verdict.ts';
import type { ReportItem } from '../../types.ts';
import { CopyFolders } from '../copy/CopyFolders.tsx';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';
import { Ring } from '../ui/Ring.tsx';
import { PartList } from './PartList.tsx';

interface SummaryProps {
  lost: ReportItem[];
  scenario: Scenario;
  progress: ReportProgress;
  pending: ReportItem[];
  copy: Copy;
  /** All of it was there before the scan. */
  isFromBefore: boolean;
  /** Places that the scan could not look into. */
  uncheckedCount: number;
  /** Programs that only the user can judge. */
  unknownCount: number;
  /** What the user has decided to lose. */
  notNeededCount: number;
  areNamesHidden: boolean;
}

/** Says what is wrong and what to do next. */
export function Summary(props: SummaryProps) {
  const { lost, scenario, progress, pending, copy, isFromBefore, areNamesHidden } = props;
  const { uncheckedCount, unknownCount, notNeededCount } = props;
  const translator = useTranslation();
  const { t } = translator;
  const { unsaved, done, total } = progress;
  const isFinished = done === total;
  const share = useSmoothNumber(isFinished ? 1 : done / total);
  const heading = useFocusOnMount<HTMLHeadingElement>();
  const hasProgram = copy.folders.some((folder) => folder.hasProgram);
  useMood(isFinished ? 'safe' : 'risk');

  function renderTitle() {
    if (isFinished && done > 0) return t(isFromBefore && progress.copy === 'done' ? 'verdict.upToDate' : 'verdict.done');
    if (lost.length === 0) return t(`verdict.${scenario}${notNeededCount > 0 ? 'Unneeded' : 'Nothing'}`);
    if (progress.copy === 'done') return t('verdict.copied', { count: total - done });
    if (progress.copy === 'partial') {
      return isFromBefore ? t('verdict.outdated') : t('verdict.partial', { count: unsaved.length });
    }
    const losses = <strong>{describeLosses(lost, translator)}</strong>;
    return <Phrase name={`verdict.${scenario}`} values={{ losses }} />;
  }

  return (
    <section className="summary">
      <Ring value={share} size="medium" tone={isFinished ? 'safe' : 'steps'} segments={total} isShared>
        {isFinished ? (
          <DrawnCheck />
        ) : (
          <p className="summary__steps">
            <b>
              {done}/{total}
            </b>
            <span>{t('verdict.steps')}</span>
          </p>
        )}
      </Ring>
      <div className="summary__text">
        <h1 ref={heading} tabIndex={-1} aria-live="polite">
          {renderTitle()}
        </h1>
        {isFinished && progress.copy === 'done' && (
          <p>{t(hasProgram ? 'verdict.doneNoteBeside' : 'verdict.doneNote', { button: t('plan.restore') })}</p>
        )}
        {(isFinished || lost.length === 0) && uncheckedCount > 0 && (
          <p className="summary__caution">{t('verdict.unchecked', { count: uncheckedCount })}</p>
        )}
        {(isFinished || lost.length === 0) && unknownCount > 0 && (
          <p className="summary__caution">{t('verdict.unknown', { count: unknownCount, title: t('unknown.title') })}</p>
        )}
        {(isFinished || lost.length === 0) && notNeededCount > 0 && (
          <p>{t('verdict.notNeeded', { count: notNeededCount, title: t('notNeeded.title') })}</p>
        )}
        {isFinished ? (
          <CopyFolders folders={copy.folders} areNamesHidden={areNamesHidden} withGuide />
        ) : (
          <PartList progress={progress} pending={pending} />
        )}
      </div>
    </section>
  );
}
