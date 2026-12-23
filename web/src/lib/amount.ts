import type { Translator } from '../i18n/translator.ts';
import { totalBytes } from './totalBytes.ts';

/** How much there is to copy, such as "5 items, 313 KB". Settings of Windows have no size worth naming. */
export function describeAmount({ t, formatBytes }: Translator, items: { sizeBytes: number | null }[]): string {
  const count = t('backup.items', { count: items.length });
  const bytes = totalBytes(items);
  return bytes > 0 ? t('backup.amount', { items: count, size: formatBytes(bytes) }) : count;
}
