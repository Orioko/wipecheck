import type { ReactNode } from 'react';
import type { ReportState } from '../../hooks/useReport.ts';
import type { Session } from '../../hooks/useSession.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { isBeforeCopy } from '../../lib/tasks.ts';
import { TaskSection } from './TaskSection.tsx';

interface TaskSectionsProps {
  state: ReportState;
  session: Session;
  onRescan: () => void;
  /** What the copy consists of. It has its place between the two kinds of tasks. */
  children: ReactNode;
}

/** Work that the copy depends on comes before it, and the rest comes after. */
export function TaskSections({ state, session, onRescan, children }: TaskSectionsProps) {
  const { t } = useTranslation();
  const { tasks, destination, isBusy, setIsTaskRunning } = state;
  const common = {
    done: session.doneTasks,
    areNamesHidden: session.areNamesHidden,
    runner: {
      destination: destination.isUnsafe ? '' : destination.folder,
      isBusy,
      onRescan,
      onRunningChange: setIsTaskRunning,
    },
  };
  return (
    <>
      <TaskSection
        id="before"
        title={t('before.title')}
        note={t('before.note')}
        tasks={tasks.filter(isBeforeCopy)}
        {...common}
      />
      {children}
      <TaskSection
        id="after"
        title={t('tasks.title')}
        note={t('tasks.note')}
        tasks={tasks.filter((task) => !isBeforeCopy(task))}
        {...common}
      />
    </>
  );
}
