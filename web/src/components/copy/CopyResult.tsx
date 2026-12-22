import { ArrowDown, TriangleAlert } from 'lucide-react';
import type { BackupState } from '../../hooks/useBackup.ts';
import type { InterfaceKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { CopyFolder } from '../../lib/copy.ts';
import { showPart } from '../../lib/motion.ts';
import type { Part } from '../../lib/reportProgress.ts';
import type { BackupSummary } from '../../types.ts';
import { IconTile } from '../ui/IconTile.tsx';
import { CopyFailures } from './CopyFailures.tsx';
import { CopyFolders } from './CopyFolders.tsx';

interface CopyResultProps {
  state: Extract<BackupState, { status: 'finished' | 'failed' }>;
  folders: CopyFolder[];
  /** Work that the copy does not solve. */
  nextParts: Part[];
  areNamesHidden: boolean;
}

function titleOf({ cancelled, failed }: BackupSummary): InterfaceKey {
  if (cancelled) return 'backup.stopped';
  return failed.length > 0 ? 'backup.partly' : 'backup.done';
}

export function CopyResult({ state, folders, nextParts, areNamesHidden }: CopyResultProps) {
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
  const title = titleOf(summary);
  const [nextPart] = nextParts;
  const stepsLeft = nextParts.reduce((sum, { left }) => sum + left, 0);
  return (
    <div role="status">
      <div className="dock__row">
        <IconTile icon={TriangleAlert} tone="caution" isDone={title === 'backup.done'} />
        <div className="dock__text">
          <p className="dock__title">{t(title, { items: t('backup.items', { count: summary.saved.length }) })}</p>
          <CopyFolders folders={folders} areNamesHidden={areNamesHidden} />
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
