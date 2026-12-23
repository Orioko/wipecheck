import { FileText } from 'lucide-react';
import { useDemoTexts } from '../useDemoTexts.ts';
import type { OpenedWindow } from './Outside.ts';
import { useOutsideDialog } from './useOutsideDialog.ts';
import { WindowFrame } from './WindowFrame.tsx';

/** A text file, one name on every line. */
export function ListWindow({ name, lines, leave }: Extract<OpenedWindow, { kind: 'list' }>) {
  const { text } = useDemoTexts();
  const { dialog, close, handleClose } = useOutsideDialog(leave);
  return (
    <WindowFrame dialog={dialog} icon={FileText} title={name} onCross={() => close()} onClose={handleClose}>
      <pre className="outside__text" tabIndex={0} aria-label={name}>
        {lines.join('\n')}
      </pre>
      <p className="outside__note">{text('demo.madeUp')}</p>
    </WindowFrame>
  );
}
