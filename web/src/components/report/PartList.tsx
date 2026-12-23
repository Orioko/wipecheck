import { ArrowRight } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { describeAmount } from '../../lib/amount.ts';
import { showPart } from '../../lib/motion.ts';
import type { Part, ReportProgress } from '../../lib/reportProgress.ts';
import type { ReportItem } from '../../types.ts';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';

interface PartListProps {
  progress: ReportProgress;
  /** What the next copy will hold. */
  pending: ReportItem[];
}

/** After a new scan with nothing left to copy, only the card of the last copy is there. */
const showCopy = () => showPart(document.getElementById('copy') ? 'copy' : 'earlier', 'nearest');

/** The way through the report in the order in which it works best. Every part leads to its place on the page. */
export function PartList({ progress, pending }: PartListProps) {
  const translator = useTranslation();
  const { t } = translator;
  const { parts, unsaved } = progress;
  const current = parts.find((part) => !part.isDone);

  function describe({ id, left, isDone }: Part): string {
    if (isDone) return t('task.isDone');
    if (id !== 'copy') return t('step.count', { count: left });
    if (pending.length === 0) return progress.copy === 'partial' ? t('backup.leftOut', { count: unsaved.length }) : t('backup.nothing');
    return describeAmount(translator, pending);
  }

  return (
    <ol className="parts">
      {parts.map((part, index) => (
        <li key={part.id}>
          <button
            className="part"
            type="button"
            data-done={part.isDone}
            aria-current={part === current ? 'step' : undefined}
            onClick={() => (part.id === 'copy' ? showCopy() : showPart(part.id))}
          >
            <span className="part__mark">{part.isDone ? <DrawnCheck /> : index + 1}</span>
            <span className="part__title">{t(`step.${part.id}`)}</span>
            <span className="part__note">{describe(part)}</span>
            <ArrowRight className="part__arrow" aria-hidden="true" />
          </button>
        </li>
      ))}
    </ol>
  );
}
