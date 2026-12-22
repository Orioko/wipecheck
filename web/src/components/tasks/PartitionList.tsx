import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { Partition } from '../../lib/tasks.ts';

/** What Windows Setup will show, and what to do with every line of it. */
export function PartitionList({ partitions }: { partitions: Partition[] }) {
  const { t, formatBytes } = useTranslation();
  return (
    <ul className="partitions">
      {partitions.map(({ name, bytes, isWindows }) => (
        <li key={name} className="partition" data-windows={isWindows}>
          <b>{name}</b>
          <span>{bytes !== null && formatBytes(bytes)}</span>
          <span className="partition__advice">{t(isWindows ? 'task.partition.delete' : 'task.partition.keep')}</span>
        </li>
      ))}
    </ul>
  );
}
