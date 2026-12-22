import { X } from 'lucide-react';
import { useEffect, useId, useRef, type ReactNode, type RefObject } from 'react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { IconButton } from './IconButton.tsx';

interface DialogProps {
  title: string;
  isOpen: boolean;
  onClose: () => void;
  /** The answer for people who press Enter. Without it the keyboard starts at the title. */
  firstFocus?: RefObject<HTMLElement | null>;
  children: ReactNode;
}

/** Stays in the page while it is closed, so that closing can be animated too. */
export function Dialog({ title, isOpen, onClose, firstFocus, children }: DialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const titleId = useId();
  const { t } = useTranslation();

  useEffect(() => {
    if (!isOpen) {
      dialog.current?.close();
      return;
    }
    dialog.current?.showModal();
    (firstFocus ?? heading).current?.focus();
  }, [isOpen, firstFocus]);

  function closeFromBackdrop(target: EventTarget): void {
    if (target === dialog.current) onClose();
  }

  return (
    <dialog
      ref={dialog}
      className="dialog"
      aria-labelledby={titleId}
      onClose={onClose}
      onClick={(event) => closeFromBackdrop(event.target)}
    >
      <div className="dialog__body">
        <header className="dialog__header">
          <h2 ref={heading} id={titleId} tabIndex={-1}>
            {title}
          </h2>
          <IconButton icon={X} label={t('settings.close')} onClick={onClose} />
        </header>
        {children}
      </div>
    </dialog>
  );
}
