import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { FilePath } from './FilePath.tsx';

interface FileListProps {
  /** The first of them. */
  files: string[];
  fileCount: number;
  areNamesHidden: boolean;
}

export function FileList({ files, fileCount, areNamesHidden }: FileListProps) {
  const { t } = useTranslation();
  const hiddenCount = fileCount - files.length;
  return (
    <>
      {files.map((file) => (
        <FilePath key={file} path={file} isHidden={areNamesHidden} />
      ))}
      {hiddenCount !== 0 && <p>{t('backup.moreFiles', { count: hiddenCount })}</p>}
    </>
  );
}
