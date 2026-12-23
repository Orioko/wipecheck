import { ChevronDown } from 'lucide-react';
import { useId } from 'react';
import { useTaskRun, type TaskRunner } from '../../hooks/useTaskRun.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { TASK_ICONS } from '../../lib/icons.ts';
import { hasAction } from '../../lib/taskActions.ts';
import type { Task } from '../../lib/tasks.ts';
import { Collapse } from '../ui/Collapse.tsx';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { IconTile } from '../ui/IconTile.tsx';
import { CopyPlaces } from './CopyPlaces.tsx';
import { DoneButton } from './DoneButton.tsx';
import { LinkList } from './LinkList.tsx';
import { PartitionList } from './PartitionList.tsx';
import { TaskFolders } from './TaskFolders.tsx';

interface TaskCardProps {
  task: Task;
  isDone: boolean;
  isOpen: boolean;
  areNamesHidden: boolean;
  runner: TaskRunner;
  onToggle: () => void;
  onDoneChange: (isDone: boolean) => void;
}

export function TaskCard({ task, isDone, isOpen, areNamesHidden, runner, onToggle, onDoneChange }: TaskCardProps) {
  const { t, say } = useTranslation();
  const { run, start } = useTaskRun(task, runner, () => onDoneChange(true));
  const contentId = useId();
  const { kind, items, links, folders, name, isNamePrivate, partitions, uploads } = task;
  const values = { name: name ? say(name, areNamesHidden && isNamePrivate) : '', count: links?.length ?? items.length };
  const isWorking = run.status === 'working';
  const isNoteFresh = run.status === 'finished' && (!isDone || run.isDone);

  return (
    <article className="card task" data-done={isDone} data-open={isOpen}>
      <div className="task__header">
        <h3>
          <button className="task__title" type="button" aria-expanded={isOpen} aria-controls={contentId} onClick={onToggle}>
            <IconTile icon={TASK_ICONS[kind]} tone={partitions ? 'caution' : 'accent'} isDone={isDone} />
            <span>{t(`task.${kind}.title`, values)}</span>
            <ChevronDown className="task__arrow" aria-hidden="true" />
          </button>
        </h3>
        <DoneButton isDone={isDone} onChange={onDoneChange} />
      </div>
      <Collapse isOpen={isOpen} id={contentId}>
        <div className="task__body">
          <p className="task__text">
            {uploads ? t(uploads.key, { ...values, count: uploads.count }) : t(`task.${kind}.text`, values)}
          </p>
          {kind === 'trust' && <TaskFolders items={items} areNamesHidden={areNamesHidden} />}
          {links && <LinkList links={links} areNamesHidden={areNamesHidden} />}
          {folders && <CopyPlaces paths={folders} areNamesHidden={areNamesHidden} />}
          {partitions && <PartitionList partitions={partitions} />}
          {hasAction(kind) && (
            <button
              className="button button--soft"
              type="button"
              disabled={isWorking || runner.isBusy}
              onClick={() => void start(kind)}
            >
              {isWorking && <span className="spinner" aria-hidden="true" />}
              {t(isWorking ? 'task.working' : `task.${kind}.button`, values)}
            </button>
          )}
        </div>
      </Collapse>
      {isNoteFresh && run.note && <p className="notice">{t(run.note.key, run.note.values)}</p>}
      <ErrorNote error={run.status === 'failed' ? run.message : null} isHidden={areNamesHidden} />
    </article>
  );
}
