import { useState } from 'react';
import type { IdSet } from '../../hooks/useIdSet.ts';
import type { TaskRunner } from '../../hooks/useTaskRun.ts';
import type { PartId } from '../../lib/reportProgress.ts';
import type { Task } from '../../lib/tasks.ts';
import { Section } from '../ui/Section.tsx';
import { TaskCard } from './TaskCard.tsx';

interface TaskSectionProps {
  id: PartId;
  title: string;
  note: string;
  tasks: Task[];
  done: IdSet;
  areNamesHidden: boolean;
  runner: TaskRunner;
}

/** One task is open at a time. Until the user chooses, it is the first one that is not done. */
type Opened = { by: 'order' } | { by: 'user'; id: string | null };

export function TaskSection({ id, title, note, tasks, done, areNamesHidden, runner }: TaskSectionProps) {
  const [opened, setOpened] = useState<Opened>({ by: 'order' });
  if (tasks.length === 0) return null;
  const openId = opened.by === 'user' ? opened.id : tasks.find((task) => !done.ids.has(task.id))?.id;

  function handleDoneChange(taskId: string, isDone: boolean): void {
    done.toggle([taskId], isDone);
    setOpened(isDone ? { by: 'order' } : { by: 'user', id: taskId });
  }

  return (
    <Section id={id} title={title} note={note}>
      {tasks.map((task) => (
        <TaskCard
          key={task.id}
          task={task}
          isDone={done.ids.has(task.id)}
          isOpen={task.id === openId}
          areNamesHidden={areNamesHidden}
          runner={runner}
          onToggle={() => setOpened({ by: 'user', id: task.id === openId ? null : task.id })}
          onDoneChange={(isDone) => handleDoneChange(task.id, isDone)}
        />
      ))}
    </Section>
  );
}
