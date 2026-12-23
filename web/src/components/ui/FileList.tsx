import type { InterfaceKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { FilePath } from './FilePath.tsx';

interface FileListProps {
  /** The first of them. */
  files: string[];
  fileCount: number;
  areNamesHidden: boolean;
  /** What to say about the others. */
  more?: InterfaceKey;
}

export function FileList({ files, fileCount, areNamesHidden, more = 'backup.moreFiles' }: FileListProps) {
  const { t } = useTranslation();
  const hiddenCount = fileCount - files.length;
  return (
    <>
      {files.map((file) => (
        <FilePath key={file} path={file} isHidden={areNamesHidden} />
      ))}
      {hiddenCount !== 0 && <p>{t(more, { count: hiddenCount })}</p>}
    </>
  );
}
