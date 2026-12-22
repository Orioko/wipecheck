import type { Category, ReportItem } from '../types.ts';
import { countLabel, formatBytes, totalBytes } from './format.ts';

function countProjects(items: ReportItem[], category: Category): number {
  return new Set(items.filter((item) => item.category === category).map((item) => item.path)).size;
}

export function describeLosses(lost: ReportItem[]): string {
  const secrets = lost.filter((item) => item.category === 'secrets').length;
  const projects = countProjects(lost, 'code');
  const parts = [
    secrets > 0 && countLabel(secrets, 'secret'),
    projects > 0 && countLabel(projects, 'code project'),
    formatBytes(totalBytes(lost)),
  ].filter((part) => part !== false);
  return new Intl.ListFormat('en', { type: 'conjunction' }).format(parts);
}
