import { useCloseQuestion } from '../../hooks/useCloseQuestion.ts';
import { useRestore } from '../../hooks/useRestore.ts';
import type { Session } from '../../hooks/useSession.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { groupByCategory } from '../../lib/categories.ts';
import { canPutBack } from '../../lib/restore.ts';
import type { RestoreReport } from '../../types.ts';
import { CloseQuestion } from '../report/CloseQuestion.tsx';
import { Section } from '../ui/Section.tsx';
import { AbsentCard } from './AbsentCard.tsx';
import { MovedDriveCard } from './MovedDriveCard.tsx';
import { NoChecksumsCard } from './NoChecksumsCard.tsx';
import { ProgramsCard } from './ProgramsCard.tsx';
import { ReplacedCard } from './ReplacedCard.tsx';
import { RestoreCard } from './RestoreCard.tsx';
import { RestoreDock } from './RestoreDock.tsx';
import { RestoreHeader } from './RestoreHeader.tsx';
import { RestoreSummary } from './RestoreSummary.tsx';

interface RestoreViewProps {
  opened: RestoreReport;
  session: Session;
  onLeave: () => void;
}

export function RestoreView({ opened, session, onLeave }: RestoreViewProps) {
  const { t } = useTranslation();
  const { areNamesHidden } = session;
  const restore = useRestore(opened);
  const { report, run, results, replaced } = restore;
  const hasMore = report.items.some((item) => canPutBack(item, results));
  const closing = useCloseQuestion(run.status === 'copying' || run.status === 'stopping');

  return (
    <div className="screen">
      <RestoreHeader session={session} restore={restore} onLeave={onLeave} />
      <main className="report">
        <RestoreSummary restore={restore} areNamesHidden={areNamesHidden} />
        <Section title={t('restore.listTitle')} note={hasMore ? t('restore.listNote') : undefined}>
          {!report.hasChecksums && <NoChecksumsCard />}
          {report.drives.map((moved) => (
            <MovedDriveCard key={moved.drive} moved={moved} restore={restore} areNamesHidden={areNamesHidden} />
          ))}
          {groupByCategory(report.items).map((group) => (
            <RestoreCard key={group.id} group={group} restore={restore} areNamesHidden={areNamesHidden} />
          ))}
          {report.hasProgramList && <ProgramsCard />}
          {replaced.length > 0 && <ReplacedCard folders={replaced} areNamesHidden={areNamesHidden} />}
          {report.absent.length > 0 && <AbsentCard titles={report.absent} areNamesHidden={areNamesHidden} />}
        </Section>
        <RestoreDock restore={restore} areNamesHidden={areNamesHidden} />
      </main>
      <CloseQuestion work="restore" isOpen={closing.isAsked} onStay={closing.dismiss} />
    </div>
  );
}
