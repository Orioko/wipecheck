import { useFocusOnMount } from '../../hooks/useFocusOnMount.ts';
import { useMood } from '../../hooks/useMood.ts';
import type { ScanState } from '../../hooks/useScan.ts';
import { useSmoothNumber } from '../../hooks/useSmoothNumber.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';
import { Ring } from '../ui/Ring.tsx';
import { CheckChips } from './CheckChips.tsx';

interface ScanScreenProps {
  progress: ScanState;
  /** Known when the scan is over. */
  lossCount: number | null;
  canStop: boolean;
  onStop: () => void;
}

export function ScanScreen({ progress, lossCount, canStop, onStop }: ScanScreenProps) {
  const { t, say } = useTranslation();
  const { label, done, total, checked } = progress;
  const isOver = lossCount !== null;
  const share = useSmoothNumber(isOver ? 1 : done / total);
  const heading = useFocusOnMount<HTMLHeadingElement>();
  useMood(lossCount === null ? 'calm' : lossCount > 0 ? 'risk' : 'safe');

  function renderCenter() {
    if (lossCount === null) return <span className="intro__percent">{Math.round(share * 100)}%</span>;
    return lossCount > 0 ? <span className="intro__percent intro__percent--found">{lossCount}</span> : <DrawnCheck />;
  }

  function renderTitle(): string {
    if (lossCount === null) return t('scan.title');
    return lossCount > 0 ? t('scan.found', { count: lossCount }) : t('scan.nothing');
  }

  return (
    <div className="screen">
      <main className="intro">
        <div
          role="progressbar"
          aria-label={t('scan.progress')}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(share * 100)}
        >
          <Ring value={share} size="large" tone={lossCount ? 'risk' : 'accent'} isSearching={!isOver} isShared>
            {renderCenter()}
          </Ring>
        </div>
        <h1 ref={heading} tabIndex={-1} aria-live="polite">
          {renderTitle()}
        </h1>
        <p className="intro__about">{done === 0 ? say(label) : t('scan.checked', { label: say(label) })}</p>
        <CheckChips checked={checked} />
        <p className="intro__promise">{t('scan.note')}</p>
        <button
          className="button button--soft intro__stop"
          type="button"
          data-over={isOver}
          disabled={!canStop}
          onClick={onStop}
        >
          {t('scan.cancel')}
        </button>
      </main>
    </div>
  );
}
