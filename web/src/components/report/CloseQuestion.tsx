import { useRef } from 'react';
import { useAction } from '../../hooks/useAction.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { stopAndClose } from '../../lib/backend.ts';
import { Dialog } from '../ui/Dialog.tsx';
import { ErrorNote } from '../ui/ErrorNote.tsx';

export function CloseQuestion({ isOpen, onStay }: { isOpen: boolean; onStay: () => void }) {
  const { t } = useTranslation();
  const stay = useRef<HTMLButtonElement>(null);
  const leaving = useAction(stopAndClose);
  return (
    <Dialog title={t('closing.title')} isOpen={isOpen} onClose={onStay} firstFocus={stay}>
      <p>{t('closing.text')}</p>
      <ErrorNote error={leaving.error} />
      <div className="dialog__buttons">
        <button className="button button--soft" type="button" onClick={leaving.run}>
          {t('closing.leave')}
        </button>
        <button ref={stay} className="button" type="button" onClick={onStay}>
          {t('closing.stay')}
        </button>
      </div>
    </Dialog>
  );
}
