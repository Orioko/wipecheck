import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { FailedCopy } from '../../types.ts';
import { FilePath } from '../ui/FilePath.tsx';

export function CopyFailures({ failed, areNamesHidden }: { failed: FailedCopy[]; areNamesHidden: boolean }) {
  const { t, say } = useTranslation();
  return (
    <ul className="failures">
      {failed.map((failure, index) => (
        <li key={index}>
          <p>
            <b>{say(failure.title, areNamesHidden)}</b> {say(failure.message, areNamesHidden)}
          </p>
          {failure.files.map((file) => (
            <FilePath key={file} path={file} isHidden={areNamesHidden} />
          ))}
          {failure.fileCount > failure.files.length && (
            <p>{t('backup.moreFiles', { count: failure.fileCount - failure.files.length })}</p>
          )}
        </li>
      ))}
    </ul>
  );
}
