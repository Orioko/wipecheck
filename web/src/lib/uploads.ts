import type { InterfaceKey } from '../i18n/locales.ts';
import type { ReportItem } from '../types.ts';

export interface UploadNote {
  key: InterfaceKey;
  /** How many files the text speaks about. */
  count: number;
  /** When the newest of them was changed. */
  changedAt: string | null;
}

const WHOLE = new Set(['cloudFolder', 'uploadsDone']);

/** The folder of a cloud as a whole. It only reminds of the sync, so it belongs to the cloud on every drive. */
export const isWholeCloud = ({ reason }: ReportItem) => WHOLE.has(reason.key);

/** What Windows knows about the uploads of a cloud. Nothing if it does not know. */
export function describeUploads(cloud: string, lost: ReportItem[], inCloud: ReportItem[]): UploadNote | null {
  const isAbout = (key: string) => (item: ReportItem) => item.reason.key === key && item.reason.args?.cloud === cloud;
  const waiting = lost.filter(isAbout('waitingUploads'));
  if (waiting.length > 0) {
    const count = waiting.reduce((sum, { reason }) => sum + Number(reason.args?.count), 0);
    const times = waiting.flatMap((item) => item.changedAt ?? []).sort();
    return { key: 'task.cloud.waiting', count, changedAt: times.at(-1) ?? null };
  }
  const folders = inCloud.filter((item) => isWholeCloud(item) && item.reason.args?.cloud === cloud);
  const areAllDone = folders.length > 0 && folders.every(isAbout('uploadsDone'));
  return areAllDone ? { key: 'task.cloud.looksDone', count: 0, changedAt: null } : null;
}
