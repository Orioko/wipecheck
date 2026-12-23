import { useMemo, useState } from 'react';
import { listCopyTasks } from '../lib/copyTasks.ts';
import { sortIntoPlaces } from '../lib/places.ts';
import { measureProgress } from '../lib/reportProgress.ts';
import { listPartitionTasks, listTasks, openItems } from '../lib/tasks.ts';
import { totalBytes } from '../lib/totalBytes.ts';
import type { ReportItem, ScanReport } from '../types.ts';
import type { Backup } from './useBackup.ts';
import { useDestination } from './useDestination.ts';
import type { LastCopy } from './useLastCopy.ts';
import { usePassword } from './usePassword.ts';
import type { Session } from './useSession.ts';

/** The list of programs weighs nothing and helps after both plans. */
const isWorthSaving = (item: ReportItem, lost: ReportItem[]) =>
  item.canCopy && (item.category === 'apps' || lost.includes(item));

export type ReportState = ReturnType<typeof useReport>;

/** Joins what the scan has found with what the user has chosen and done. */
export function useReport(report: ScanReport, session: Session, backup: Backup, lastCopy: LastCopy) {
  const { scenario, doneTasks, ticks, tick, folder } = session;
  const { saved } = backup.copy;
  const [isTaskRunning, setIsTaskRunning] = useState(false);
  const password = usePassword();

  const places = useMemo(() => sortIntoPlaces(report.items, scenario, report.systemDrive), [report, scenario]);
  const foundTasks = useMemo(() => listTasks(places), [places]);
  const isTicked = (item: ReportItem) => ticks.get(item.id) ?? isWorthSaving(item, places.lost);
  const ticked = new Set(report.items.filter(isTicked).map((item) => item.id));
  const pending = report.items.filter((item) => ticked.has(item.id) && !saved.has(item.id));

  const destination = useDestination({
    scenario,
    systemDrive: report.systemDrive,
    neededBytes: totalBytes(pending),
    chosen: folder,
  });
  const tasks = [
    ...foundTasks,
    ...listCopyTasks(backup.copy, destination.drives, scenario),
    ...listPartitionTasks(report, scenario),
  ];

  return {
    places,
    tasks,
    pending,
    backup,
    lastCopy,
    destination,
    password,
    progress: measureProgress(places, tasks, saved, doneTasks.ids),
    selection: { ids: ticked, toggle: tick },
    /** Copied without the passwords, which the user has to export. */
    partlySaved: openItems(tasks, 'passwords', doneTasks.ids),
    /** What cannot be copied and belongs to a task that is done. */
    savedByHand: new Set(
      tasks.flatMap(({ id, items }) =>
        doneTasks.ids.has(id) ? items.filter((item) => !item.canCopy).map((item) => item.id) : [],
      ),
    ),
    /** Files of open programs, which cannot be copied completely. */
    inUse: openItems(tasks, 'close', doneTasks.ids),
    openApps: tasks.flatMap(({ id, kind, name }) => (kind === 'close' && name && !doneTasks.ids.has(id) ? [name] : [])),
    isBusy: backup.isBusy || lastCopy.isBusy || isTaskRunning || password.isChanging,
    setIsTaskRunning,
  };
}

/** There is nothing left to copy, and the top of the page says where the copy is. */
export function isCopyOver({ backup, pending, progress }: ReportState): boolean {
  const { state } = backup;
  if (pending.length > 0) return false;
  if (state.status === 'idle') return progress.copy === 'done';
  const isComplete = state.status === 'finished' && !state.summary.cancelled && state.summary.failed.length === 0;
  return isComplete && progress.done === progress.total;
}
