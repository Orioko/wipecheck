import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { totalBytes } from '../../lib/totalBytes.ts';
import type { ReportItem } from '../../types.ts';

export function CardTotals({ items }: { items: ReportItem[] }) {
  const { formatBytes } = useTranslation();
  const bytes = totalBytes(items);
  return (
    <>
      <b>{items.length}</b>
      {bytes > 0 && <span>{formatBytes(bytes)}</span>}
    </>
  );
}
