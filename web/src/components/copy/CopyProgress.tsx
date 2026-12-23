import type { Copying } from '../../hooks/useBackup.ts';
import { useSmoothNumber } from '../../hooks/useSmoothNumber.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { Ring } from '../ui/Ring.tsx';
import { TimeLeft } from './TimeLeft.tsx';

interface CopyProgressProps {
  state: Copying & { status: 'copying' | 'stopping' };
  /** What happens right now. */
  title: string;
  /** The name of the progress bar for screen readers. */
  name: string;
  onStop: () => void;
}

export function CopyProgress({ state, title, name, onStop }: CopyProgressProps) {
  const { t, formatBytes } = useTranslation();
  const isStopping = state.status === 'stopping';
  const copied = Math.min(state.copiedBytes, state.totalBytes);
  const share = useSmoothNumber(copied / Math.max(state.totalBytes, 1));

  return (
    <div className="dock__row">
      <div
        role="progressbar"
        aria-label={name}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(share * 100)}
      >
        <Ring value={share} size="small" isSearching>
          <span className="dock__percent">{Math.floor(share * 100)}%</span>
        </Ring>
      </div>
      <div className="dock__text">
        <p className="dock__title">{title}</p>
        <p className="dock__amount">
          {t('backup.bytes', { copied: formatBytes(copied), total: formatBytes(state.totalBytes) })}
          {!isStopping && <TimeLeft movedBytes={copied - state.keptBytes} bytesLeft={state.totalBytes - copied} />}
        </p>
      </div>
      <button className="button button--soft" type="button" disabled={isStopping} onClick={onStop}>
        {t(isStopping ? 'backup.stopping' : 'backup.stop')}
      </button>
    </div>
  );
}
