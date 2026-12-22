import { startTransition, useState, ViewTransition } from 'react';
import type { Session } from '../../hooks/useSession.ts';
import type { RestoreReport } from '../../types.ts';
import { ChooseCopy } from './ChooseCopy.tsx';
import { RestoreView } from './RestoreView.tsx';

/** From the choice of a copy to its files in their old places. */
export function RestoreScreen({ session, onLeave }: { session: Session; onLeave: () => void }) {
  const [report, setReport] = useState<RestoreReport | null>(null);
  const show = (next: RestoreReport | null) => startTransition(() => setReport(next));
  return (
    <ViewTransition key={report ? 'files' : 'choice'} enter="screen-in" exit="screen-out" default="none">
      {report ? (
        <RestoreView opened={report} session={session} onLeave={() => show(null)} />
      ) : (
        <ChooseCopy areNamesHidden={session.areNamesHidden} onOpen={show} onLeave={onLeave} />
      )}
    </ViewTransition>
  );
}
