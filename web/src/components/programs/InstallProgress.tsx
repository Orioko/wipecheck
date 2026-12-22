import type { Install } from '../../hooks/useInstall.ts';
import { useSmoothNumber } from '../../hooks/useSmoothNumber.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { stateOfProgram } from '../../lib/programs.ts';
import type { ProgramChoice } from '../../types.ts';
import { Ring } from '../ui/Ring.tsx';

interface InstallProgressProps {
  programs: ProgramChoice[];
  /** The programs of this run. */
  ids: string[];
  install: Install;
}

export function InstallProgress({ programs, ids, install }: InstallProgressProps) {
  const { t } = useTranslation();
  const { run, outcomes, stop } = install;
  const isStopping = run.status === 'stopping';
  const done = ids.filter((id) => outcomes.get(id)).length;
  const current = programs.find((program) => stateOfProgram(program, outcomes) === 'installing')?.name ?? '';
  const share = useSmoothNumber(done / ids.length);
  return (
    <div className="install install--running">
      <div
        role="progressbar"
        aria-label={t('programs.progressName')}
        aria-valuemin={0}
        aria-valuemax={ids.length}
        aria-valuenow={done}
      >
        <Ring value={share} size="small" isSearching>
          <span className="dock__percent">{Math.floor(share * 100)}%</span>
        </Ring>
      </div>
      <div className="install__text">
        <p className="install__title">{t(isStopping ? 'programs.stopsAfter' : 'programs.now', { name: current })}</p>
        <p>{t('programs.progress', { done, total: ids.length })}</p>
      </div>
      <button className="button button--soft" type="button" disabled={isStopping} onClick={stop}>
        {t(isStopping ? 'backup.stopping' : 'backup.stop')}
      </button>
    </div>
  );
}
