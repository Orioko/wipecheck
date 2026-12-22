import { useMemo, useState } from 'react';
import { listCopyTasks } from '../lib/copyTasks.ts';
import { sortIntoPlaces } from '../lib/places.ts';
import { measureProgress } from '../lib/reportProgress.ts';
import { listTasks, openItems } from '../lib/tasks.ts';
import { totalBytes } from '../lib/totalBytes.ts';
import type { ReportItem, ScanReport } from '../types.ts';
import { useBackup } from './useBackup.ts';
import { useDestination } from './useDestination.ts';
import type { Session } from './useSession.ts';

/** The list of programs weighs nothing and helps after both plans. */
const isWorthSaving = (item: ReportItem, lost: ReportItem[]) =>
  item.canCopy && (item.category === 'apps' || lost.includes(item));

export type ReportState = ReturnType<typeof useReport>;

/** Joins what the scan has found with what the user has chosen and done. */
export function useReport(report: ScanReport, session: Session) {
  const { scenario, doneTasks, ticks, tick, folder } = session;
  const backup = useBackup();
  const { saved } = backup.copy;
  const [isTaskRunning, setIsTaskRunning] = useState(false);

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
  const tasks = [...foundTasks, ...listCopyTasks(backup.copy, destination.drives, scenario)];

  return {
    places,
    tasks,
    pending,
    backup,
    destination,
    progress: measureProgress(places, tasks, saved, doneTasks.ids),
    selection: { ids: ticked, toggle: tick },
    /** Copied without the passwords, which the user has to export. */
    partlySaved: openItems(tasks, 'passwords', doneTasks.ids),
    /** Files of open programs, which cannot be copied completely. */
    inUse: openItems(tasks, 'close', doneTasks.ids),
    openApps: tasks.flatMap(({ id, kind, name }) => (kind === 'close' && name && !doneTasks.ids.has(id) ? [name] : [])),
    isBusy: backup.isBusy || isTaskRunning,
    setIsTaskRunning,
  };
}
