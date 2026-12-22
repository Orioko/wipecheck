import type { Install } from '../../hooks/useInstall.ts';
import type { Restore } from '../../hooks/useRestore.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { countIn } from '../../lib/programs.ts';
import type { ProgramChoice } from '../../types.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { InstallProgress } from './InstallProgress.tsx';

interface InstallBarProps {
  programs: ProgramChoice[];
  chosen: ProgramChoice[];
  install: Install;
  restore: Restore;
}

/** Stays in sight also while the list of programs is closed. */
export function InstallBar({ programs, chosen, install, restore }: InstallBarProps) {
  const { t } = useTranslation();
  const { run, outcomes } = install;
  const needsRestart = countIn(programs, outcomes, 'needsRestart') > 0;

  /** A program that has come back can have the folder that a browser or Steam was waiting for. */
  const start = () => void install.start(chosen.map((program) => program.id)).then(restore.checkAgain);

  if (run.status === 'installing' || run.status === 'stopping') {
    return <InstallProgress programs={programs} ids={run.ids} install={install} />;
  }
  if (chosen.length === 0 && !needsRestart && run.status !== 'failed') return null;
  return (
    <div className="install">
      <div className="install__text">
        {needsRestart && <p className="install__restart">{t('programs.restart')}</p>}
        {chosen.length > 0 && <p>{t('programs.agree')}</p>}
      </div>
      {chosen.length > 0 && (
        <button className="button button--soft" type="button" disabled={restore.isBusy} onClick={start}>
          {t('programs.start', { count: chosen.length })}
        </button>
      )}
      <ErrorNote error={run.status === 'failed' ? run.message : null} />
    </div>
  );
}
