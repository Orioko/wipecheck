import { X, type LucideIcon } from 'lucide-react';
import { useId, type ReactNode, type RefObject } from 'react';
import { useDemoTexts } from '../useDemoTexts.ts';

interface WindowFrameProps {
  dialog: RefObject<HTMLDialogElement | null>;
  icon: LucideIcon;
  title: string;
  isWide?: boolean;
  onCross: () => void;
  /** Runs also after the key Escape. */
  onClose: () => void;
  children: ReactNode;
}

/** A made-up window of Windows, and it says so. */
export function WindowFrame({ dialog, icon: Icon, title, isWide = false, onCross, onClose, children }: WindowFrameProps) {
  const { text } = useDemoTexts();
  const titleId = useId();
  return (
    <dialog className="outside" data-wide={isWide} ref={dialog} aria-labelledby={titleId} onClose={onClose}>
      <header className="outside__bar">
        <Icon aria-hidden="true" />
        <h2 id={titleId}>{title}</h2>
        <span className="outside__tag">{text('demo.tag')}</span>
        <button className="icon-button" type="button" title={text('demo.close')} aria-label={text('demo.close')} onClick={onCross}>
          <X aria-hidden="true" />
        </button>
      </header>
      {children}
    </dialog>
  );
}
