import type { ReportItem, ScanReport } from '../../../web/src/types.ts';
import { isInside } from './disk/paths.ts';

/** Leaves out what this PC does not have and what the visitor does not want to be checked. */
export function narrowReport(
  report: ScanReport,
  isThere: (item: ReportItem) => boolean,
  skipped: string[],
): ScanReport {
  const isSkipped = ({ path }: ReportItem) => path !== '' && skipped.some((folder) => isInside(path, folder));
  return { ...report, items: report.items.filter((item) => isThere(item) && !isSkipped(item)), skipped };
}
