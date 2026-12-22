import type { Category, ReportItem } from '../types.ts';
import type { Translator } from '../i18n/translator.ts';
import { totalBytes } from './totalBytes.ts';

function countProjects(items: ReportItem[], category: Category): number {
  return new Set(items.filter((item) => item.category === category).map((item) => item.path)).size;
}

const keepNumbersWithWords = (text: string) => text.replace(/(\d) /g, '$1\u00a0');

/** Something is always named, also when the size is not known. */
export function describeLosses(lost: ReportItem[], { t, formatBytes, formatList }: Translator): string {
  const secrets = lost.filter((item) => item.category === 'secrets').length;
  const projects = countProjects(lost, 'code');
  const bytes = totalBytes(lost);
  const named = [
    secrets > 0 && t('verdict.secrets', { count: secrets }),
    projects > 0 && t('verdict.projects', { count: projects }),
    bytes > 0 && t('verdict.data', { size: formatBytes(bytes) }),
  ].filter((part) => part !== false);
  const parts = named.length > 0 ? named : [t('backup.items', { count: lost.length })];
  return formatList(parts.map(keepNumbersWithWords));
}
