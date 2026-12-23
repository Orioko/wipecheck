import type { CheckRun } from '../../hooks/useCopyCheck.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { FileList } from '../ui/FileList.tsx';

/** What came out of reading the files of the copy again. */
export function CheckResult({ run, areNamesHidden }: { run: CheckRun; areNamesHidden: boolean }) {
  const { t } = useTranslation();
  if (run.status === 'failed') return <ErrorNote error={run.message} isHidden={areNamesHidden} />;
  if (run.status !== 'finished') return null;
  const { fileCount, badFiles, badCount, badItems, unknownCopies, cancelled } = run.result;
  return (
    <>
      {badCount > 0 && (
        <div className="notice notice--risk check-result__bad">
          <p>
            <b>{t('earlier.badFiles', { count: badCount })}</b>
          </p>
          <FileList files={badFiles} fileCount={badCount} areNamesHidden={areNamesHidden} more="list.more" />
          {badItems.length > 0 && <p>{t('earlier.badFilesNote')}</p>}
        </div>
      )}
      {cancelled && <p className="expander__note">{t('earlier.stopped')}</p>}
      {!cancelled && badCount === 0 && fileCount > 0 && (
        <p className="check-result__good">
          <DrawnCheck />
          {t('earlier.intact', { count: fileCount })}
        </p>
      )}
      {unknownCopies > 0 && <p className="expander__note">{t('earlier.unknown')}</p>}
    </>
  );
}
