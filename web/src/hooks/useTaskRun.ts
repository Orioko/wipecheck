import { useState } from 'react';
import { toMessage } from '../lib/backend.ts';
import { runTask, type ActionKind, type TaskContext, type TaskOutcome } from '../lib/taskActions.ts';
import type { Task } from '../lib/tasks.ts';
import type { Message } from '../types.ts';

export interface TaskRunner extends TaskContext {
  /** Something else is running, so nothing new can start. */
  isBusy: boolean;
  onRunningChange: (isRunning: boolean) => void;
}

type TaskRun =
  | { status: 'idle' | 'working' }
  | ({ status: 'finished' } & TaskOutcome)
  | { status: 'failed'; message: Message };

export function useTaskRun(task: Task, runner: TaskRunner, onDone: () => void) {
  const [run, setRun] = useState<TaskRun>({ status: 'idle' });

  async function start(kind: ActionKind): Promise<void> {
    setRun({ status: 'working' });
    runner.onRunningChange(true);
    try {
      const outcome = await runTask(kind, task, runner);
      setRun({ status: 'finished', ...outcome });
      if (outcome.isDone) onDone();
    } catch (error) {
      setRun({ status: 'failed', message: toMessage(error) });
    } finally {
      runner.onRunningChange(false);
    }
  }

  return { run, start };
}
