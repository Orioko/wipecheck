import { useMemo } from 'react';
import type { Backup } from '../../hooks/useBackup.ts';
import { useCloseQuestion } from '../../hooks/useCloseQuestion.ts';
import type { LastCopy } from '../../hooks/useLastCopy.ts';
import { isCopyOver, useReport } from '../../hooks/useReport.ts';
import type { Session } from '../../hooks/useSession.ts';
import { countChangedFiles, countItems } from '../../lib/comparison.ts';
import { listForCopy } from '../../lib/places.ts';
import type { ReportItem, ScanReport } from '../../types.ts';
import { CopyDock } from '../copy/CopyDock.tsx';
import { EarlierCard } from '../earlier/EarlierCard.tsx';
import { LossSection } from '../losses/LossSection.tsx';
import { UnknownSection } from '../losses/UnknownSection.tsx';
import type { RowContext } from '../losses/rows.ts';
import { NotNeededSection } from '../rest/NotNeededSection.tsx';
import { SafeSection } from '../rest/SafeSection.tsx';
import { UncheckedSection } from '../rest/UncheckedSection.tsx';
import { TaskSections } from '../tasks/TaskSections.tsx';
import { CloseQuestion } from './CloseQuestion.tsx';
import { LeftOutNote } from './LeftOutNote.tsx';
import { ReportHeader } from './ReportHeader.tsx';
import { Summary } from './Summary.tsx';

interface ReportProps {
  report: ScanReport;
  session: Session;
  backup: Backup;
  lastCopy: LastCopy;
  onRescan: () => void;
}

export function Report({ report, session, backup, lastCopy, onRescan }: ReportProps) {
  const { scenario, areNamesHidden } = session;
  const state = useReport(report, session, backup, lastCopy);
  const { places, progress, pending, selection, notNeeded, partlySaved, savedByHand, isBusy } = state;
  const { comparison } = lastCopy;
  const { saved } = backup.copy;
  const closing = useCloseQuestion(isBusy);
  const changed = useMemo(() => countChangedFiles(comparison), [comparison]);
  const damaged = useMemo(() => new Set(comparison?.damaged), [comparison]);
  const rows: RowContext = {
    selection,
    notNeeded,
    saved,
    partlySaved,
    changed,
    damaged,
    savedByHand,
    isBusy,
    areNamesHidden,
  };

  const isSaved = progress.copy === 'done';
  const countUnsaved = (items: ReportItem[]) => items.filter((item) => !saved.has(item.id)).length;

  return (
    <div className="screen">
      <ReportHeader
        session={session}
        search={{ places, report, rows, isSaved }}
        isBusy={isBusy}
        onRescan={onRescan}
      />
      <main className="report">
        <Summary
          lost={places.lost}
          scenario={scenario}
          progress={progress}
          pending={pending}
          copy={backup.copy}
          isFromBefore={comparison !== null && backup.state.status === 'idle'}
          uncheckedCount={report.problems.length}
          unknownCount={countUnsaved([...places.unknown, ...places.small])}
          notNeededCount={countUnsaved(places.notNeeded)}
          areNamesHidden={areNamesHidden}
        />
        {/* A new copy has a report of its own at the bottom. */}
        {comparison && backup.state.status !== 'finished' && (
          <EarlierCard
            comparison={comparison}
            lastCopy={lastCopy}
            counts={countItems(comparison, listForCopy(places), saved)}
            isFolderKnown={progress.done === progress.total}
            isBusy={isBusy}
            areNamesHidden={areNamesHidden}
          />
        )}
        <TaskSections state={state} session={session} onRescan={onRescan}>
          <LossSection items={places.lost} rows={rows} isSaved={isSaved} />
          <UnknownSection places={places} rows={rows} />
        </TaskSections>
        <UncheckedSection report={report} areNamesHidden={areNamesHidden} />
        <SafeSection places={places} report={report} rows={rows} />
        <NotNeededSection items={places.notNeeded} rows={rows} />
        <div className="report__bottom">
          <LeftOutNote notNeeded={notNeeded} areNamesHidden={areNamesHidden} />
          {!isCopyOver(state) && <CopyDock state={state} session={session} />}
        </div>
      </main>
      <CloseQuestion work="backup" isOpen={closing.isAsked} onStay={closing.dismiss} />
    </div>
  );
}
