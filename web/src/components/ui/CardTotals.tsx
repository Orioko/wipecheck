import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { totalBytes } from '../../lib/totalBytes.ts';

export function CardTotals({ items }: { items: { sizeBytes: number | null }[] }) {
  const { formatBytes } = useTranslation();
  const bytes = totalBytes(items);
  return (
    <>
      <b>{items.length}</b>
      {bytes > 0 && <span>{formatBytes(bytes)}</span>}
    </>
  );
}
