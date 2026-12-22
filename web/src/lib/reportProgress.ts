import type { ReportItem } from '../types.ts';
import type { ItemsByPlace } from './places.ts';
import { isBeforeCopy, type Task } from './tasks.ts';

type CopyStep = 'none' | 'todo' | 'partial' | 'done';
export type PartId = 'before' | 'copy' | 'after';

export interface Part {
  id: PartId;
  isDone: boolean;
  /** Steps that are left in this part. */
  left: number;
}

export interface ReportProgress {
  copy: CopyStep;
  /** What would be lost, can be copied, and is in no copy yet. */
  unsaved: ReportItem[];
  done: number;
  total: number;
  parts: Part[];
}

function copyStepOf(toSave: ReportItem[], unsaved: ReportItem[]): CopyStep {
  if (toSave.length === 0) return 'none';
  if (unsaved.length === 0) return 'done';
  return unsaved.length === toSave.length ? 'todo' : 'partial';
}

function taskPart(id: PartId, tasks: Task[], done: ReadonlySet<string>): Part[] {
  const left = tasks.filter((task) => !done.has(task.id)).length;
  return tasks.length === 0 ? [] : [{ id, isDone: left === 0, left }];
}

/** Saving a copy is one step, and so is every task. */
export function measureProgress(
  places: ItemsByPlace,
  tasks: Task[],
  saved: ReadonlySet<string>,
  doneTasks: ReadonlySet<string>,
): ReportProgress {
  const toSave = places.lost.filter((item) => item.canCopy);
  const unsaved = toSave.filter((item) => !saved.has(item.id));
  const copy = copyStepOf(toSave, unsaved);
  const copyPart: Part[] = copy === 'none' ? [] : [{ id: 'copy', isDone: copy === 'done', left: copy === 'done' ? 0 : 1 }];
  const before = tasks.filter(isBeforeCopy);
  const after = tasks.filter((task) => !isBeforeCopy(task));
  const total = tasks.length + copyPart.length;
  const parts = [...taskPart('before', before, doneTasks), ...copyPart, ...taskPart('after', after, doneTasks)];
  return { copy, unsaved, done: total - parts.reduce((sum, { left }) => sum + left, 0), total, parts };
}
