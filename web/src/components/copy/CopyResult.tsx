import { ArrowDown, Plus, TriangleAlert } from 'lucide-react';
import type { BackupState } from '../../hooks/useBackup.ts';
import type { InterfaceKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { findSecrecy, type Copy } from '../../lib/copy.ts';
import { showPart } from '../../lib/motion.ts';
import type { Part } from '../../lib/reportProgress.ts';
import type { BackupSummary, ReportItem } from '../../types.ts';
import { IconTile } from '../ui/IconTile.tsx';
import { CopyFailures } from './CopyFailures.tsx';
import { CopyFolders } from './CopyFolders.tsx';

interface CopyResultProps {
  state: Extract<BackupState, { status: 'finished' | 'failed' }>;
  /** All attempts together. */
  copy: Copy;
  /** Work that the copy does not solve. */
  nextParts: Part[];
  /** What would be lost and was not ticked. */
  leftOut: ReportItem[];
  onAdd: (ids: string[]) => void;
  areNamesHidden: boolean;
}

function titleOf({ cancelled, failed }: BackupSummary): InterfaceKey {
  if (cancelled) return 'backup.stopped';
  return failed.length > 0 ? 'backup.partly' : 'backup.done';
}

export function CopyResult({ state, copy, nextParts, leftOut, onAdd, areNamesHidden }: CopyResultProps) {
  const { t, say } = useTranslation();
  if (state.status === 'failed') {
    return (
      <div className="dock__row" role="alert">
        <IconTile icon={TriangleAlert} tone="risk" />
        <p className="dock__text dock__warning">{say(state.message, areNamesHidden)}</p>
      </div>
    );
  }
  const { summary } = state;
  const secrecy = findSecrecy(copy.folders);
  const title = titleOf(summary);
  const [nextPart] = nextParts;
  const stepsLeft = nextParts.reduce((sum, { left }) => sum + left, 0);
  return (
    <div role="status">
      <div className="dock__row">
        <IconTile icon={TriangleAlert} tone="caution" isDone={title === 'backup.done' && leftOut.length === 0} />
        <div className="dock__text">
          <p className="dock__title">{t(title, { items: t('backup.items', { count: copy.saved.size }) })}</p>
          {secrecy !== 'open' && <p>{t(secrecy === 'partly' ? 'backup.partlyEncrypted' : 'backup.encrypted')}</p>}
          {leftOut.length > 0 && (
            <button
              className="button button--link folders__guide"
              type="button"
              onClick={() => onAdd(leftOut.map((item) => item.id))}
            >
              <Plus aria-hidden="true" />
              {t('backup.addLeftOut', { count: leftOut.length })}
            </button>
          )}
          {copy.folders.length > 1 && <p>{t('backup.keepAll')}</p>}
          <CopyFolders folders={copy.folders} areNamesHidden={areNamesHidden} />
        </div>
        {nextPart && (
          <button className="button" type="button" onClick={() => showPart(nextPart.id)}>
            {t('backup.next', { count: stepsLeft })}
            <ArrowDown aria-hidden="true" />
          </button>
        )}
      </div>
      {summary.failed.length > 0 && <CopyFailures failed={summary.failed} areNamesHidden={areNamesHidden} />}
    </div>
  );
}
