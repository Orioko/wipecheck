import { useAction } from '../../hooks/useAction.ts';
import type { Restore } from '../../hooks/useRestore.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { openPage } from '../../lib/backend.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';

export function NoWinget({ restore }: { restore: Restore }) {
  const { t, say } = useTranslation();
  const opening = useAction(() => openPage('appInstaller'));
  const checking = useAction(restore.checkAgain);
  return (
    <div className="install">
      <p className="install__text">{say({ key: 'wingetMissing' })}</p>
      <div className="install__buttons">
        <button className="button button--soft" type="button" onClick={() => opening.run()}>
          {t('programs.openStore')}
        </button>
        <button className="button button--soft" type="button" disabled={restore.isBusy} onClick={() => checking.run()}>
          {t('restore.checkAgain')}
        </button>
      </div>
      <ErrorNote error={opening.error ?? checking.error} />
    </div>
  );
}
