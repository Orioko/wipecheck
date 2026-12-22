import { useRef } from 'react';
import { useAction } from '../../hooks/useAction.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { stopAndClose } from '../../lib/backend.ts';
import { Dialog } from '../ui/Dialog.tsx';
import { ErrorNote } from '../ui/ErrorNote.tsx';

interface CloseQuestionProps {
  /** What would be cut short. */
  work: 'backup' | 'restore' | 'install';
  isOpen: boolean;
  onStay: () => void;
}

const TEXTS = {
  backup: { title: 'closing.title', text: 'closing.text', stay: 'closing.stay' },
  restore: { title: 'closing.restoreTitle', text: 'closing.restoreText', stay: 'closing.restoreStay' },
  install: { title: 'closing.installTitle', text: 'closing.installText', stay: 'closing.installStay' },
} as const;

export function CloseQuestion({ work, isOpen, onStay }: CloseQuestionProps) {
  const texts = TEXTS[work];
  const { t } = useTranslation();
  const stay = useRef<HTMLButtonElement>(null);
  const leaving = useAction(stopAndClose);
  return (
    <Dialog title={t(texts.title)} isOpen={isOpen} onClose={onStay} firstFocus={stay}>
      <p>{t(texts.text)}</p>
      <ErrorNote error={leaving.error} />
      <div className="dialog__buttons">
        <button className="button button--soft" type="button" onClick={leaving.run}>
          {t('closing.leave')}
        </button>
        <button ref={stay} className="button" type="button" onClick={onStay}>
          {t(texts.stay)}
        </button>
      </div>
    </Dialog>
  );
}
