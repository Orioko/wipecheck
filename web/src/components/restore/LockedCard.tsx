import { LockKeyhole } from 'lucide-react';
import { useState } from 'react';
import type { Restore } from '../../hooks/useRestore.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { UnlockDialog } from '../password/UnlockDialog.tsx';
import { NoteCard } from './NoteCard.tsx';

/** Copies of this PC that the password did not open. */
export function LockedCard({ restore, areNamesHidden }: { restore: Restore; areNamesHidden: boolean }) {
  const { t } = useTranslation();
  const [isAsking, setIsAsking] = useState(false);

  async function unlock(password: string): Promise<void> {
    await restore.unlock(password);
    setIsAsking(false);
  }

  return (
    <>
      <NoteCard
        icon={LockKeyhole}
        tone="caution"
        title={t('password.lockedTitle')}
        note={t('password.lockedNote')}
        action={
          <button
            className="button button--soft"
            type="button"
            disabled={restore.isBusy}
            onClick={() => setIsAsking(true)}
          >
            {t('password.enter')}
          </button>
        }
      />
      <UnlockDialog
        isOpen={isAsking}
        onClose={() => setIsAsking(false)}
        onUnlock={unlock}
        areNamesHidden={areNamesHidden}
      />
    </>
  );
}
