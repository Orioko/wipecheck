import type { BackupState } from '../../hooks/useBackup.ts';
import { useSmoothNumber } from '../../hooks/useSmoothNumber.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { Ring } from '../ui/Ring.tsx';

interface CopyProgressProps {
  state: Extract<BackupState, { status: 'copying' | 'stopping' }>;
  areNamesHidden: boolean;
  onStop: () => void;
}

export function CopyProgress({ state, areNamesHidden, onStop }: CopyProgressProps) {
  const { t, say, formatBytes } = useTranslation();
  const isStopping = state.status === 'stopping';
  const copied = Math.min(state.copiedBytes, state.totalBytes);
  const share = useSmoothNumber(copied / Math.max(state.totalBytes, 1));
  const label = state.label ? t('backup.copying', { label: say(state.label, areNamesHidden) }) : t('backup.checking');

  return (
    <div className="dock__row">
      <div
        role="progressbar"
        aria-label={t('backup.progress')}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(share * 100)}
      >
        <Ring value={share} size="small" isSearching>
          <span className="dock__percent">{Math.floor(share * 100)}%</span>
        </Ring>
      </div>
      <div className="dock__text">
        <p className="dock__title">{label}</p>
        <p>{t('backup.bytes', { copied: formatBytes(copied), total: formatBytes(state.totalBytes) })}</p>
      </div>
      <button className="button button--soft" type="button" disabled={isStopping} onClick={onStop}>
        {t(isStopping ? 'backup.stopping' : 'backup.stop')}
      </button>
    </div>
  );
}
