import { AppWindow } from 'lucide-react';
import { useDemoTexts } from '../useDemoTexts.ts';
import type { OpenedWindow } from './Outside.ts';
import { useOutsideDialog } from './useOutsideDialog.ts';
import { WindowFrame } from './WindowFrame.tsx';

/** Stands in for a program or a page that the demo does not have. */
export function ProgramWindow({ name, leave }: Extract<OpenedWindow, { kind: 'program' }>) {
  const { text } = useDemoTexts();
  const { dialog, close, handleClose } = useOutsideDialog(leave);
  const title = typeof name === 'string' ? name : text(name.key);
  return (
    <WindowFrame dialog={dialog} icon={AppWindow} title={title} onCross={() => close()} onClose={handleClose}>
      <p className="outside__message">{text('demo.program', { name: title })}</p>
      <div className="outside__buttons">
        <button className="button" type="button" onClick={() => close()}>
          {text('demo.close')}
        </button>
      </div>
    </WindowFrame>
  );
}
