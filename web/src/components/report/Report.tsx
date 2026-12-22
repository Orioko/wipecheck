import type { Backup } from '../../hooks/useBackup.ts';
import { useCloseQuestion } from '../../hooks/useCloseQuestion.ts';
import { isCopyOver, useReport } from '../../hooks/useReport.ts';
import type { Session } from '../../hooks/useSession.ts';
import type { ScanReport } from '../../types.ts';
import { CopyDock } from '../copy/CopyDock.tsx';
import { LossSection } from '../losses/LossSection.tsx';
import { UnknownSection } from '../losses/UnknownSection.tsx';
import type { RowContext } from '../losses/rows.ts';
import { SafeSection } from '../rest/SafeSection.tsx';
import { UncheckedSection } from '../rest/UncheckedSection.tsx';
import { TaskSections } from '../tasks/TaskSections.tsx';
import { CloseQuestion } from './CloseQuestion.tsx';
import { ReportHeader } from './ReportHeader.tsx';
import { Summary } from './Summary.tsx';

interface ReportProps {
  report: ScanReport;
  session: Session;
  backup: Backup;
  onRescan: () => void;
}

export function Report({ report, session, backup, onRescan }: ReportProps) {
  const { scenario, areNamesHidden } = session;
  const state = useReport(report, session, backup);
  const { places, progress, pending, selection, partlySaved, savedByHand, isBusy } = state;
  const closing = useCloseQuestion(isBusy);
  const rows: RowContext = { selection, saved: backup.copy.saved, partlySaved, savedByHand, isBusy, areNamesHidden };

  return (
    <div className="screen">
      <ReportHeader session={session} isBusy={isBusy} onRescan={onRescan} />
      <main className="report">
        <Summary
          lost={places.lost}
          scenario={scenario}
          progress={progress}
          pending={pending}
          copy={backup.copy}
          uncheckedCount={report.problems.length}
          unknownCount={places.unknown.filter((item) => !backup.copy.saved.has(item.id)).length}
          areNamesHidden={areNamesHidden}
        />
        <TaskSections state={state} session={session} onRescan={onRescan}>
          <LossSection items={places.lost} rows={rows} isSaved={progress.copy === 'done'} />
          <UnknownSection items={places.unknown} rows={rows} />
        </TaskSections>
        <UncheckedSection report={report} areNamesHidden={areNamesHidden} />
        <SafeSection places={places} report={report} rows={rows} />
        {!isCopyOver(state) && <CopyDock state={state} session={session} />}
      </main>
      <CloseQuestion work="backup" isOpen={closing.isAsked} onStay={closing.dismiss} />
    </div>
  );
}
