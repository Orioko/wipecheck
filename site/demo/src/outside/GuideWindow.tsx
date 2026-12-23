import { FileText } from 'lucide-react';
import { useRef } from 'react';
import { folderOfLink } from './guideLinks.ts';
import type { OpenedWindow } from './Outside.ts';
import { useOutsideDialog } from './useOutsideDialog.ts';
import { WindowFrame } from './WindowFrame.tsx';

type GuideWindowProps = Extract<OpenedWindow, { kind: 'guide' }> & { onFolder: (folder: string) => void };

/** The page that the program has just written into the copy. */
export function GuideWindow({ name, page, folder, leave, onFolder }: GuideWindowProps) {
  const { dialog, close, handleClose } = useOutsideDialog(leave);
  const frame = useRef<HTMLIFrameElement>(null);

  function handleClick(event: MouseEvent): void {
    const href = (event.target as Element).closest('a')?.getAttribute('href');
    if (!href) return;
    event.preventDefault();
    onFolder(folderOfLink(href, folder));
  }

  /* Neither clicks nor keys leave a frame by themselves. */
  function listen(): void {
    const guide = frame.current!.contentDocument!;
    guide.addEventListener('click', handleClick);
    guide.addEventListener('keydown', ({ key }) => {
      if (key === 'Escape') close();
    });
  }

  return (
    <WindowFrame dialog={dialog} icon={FileText} title={name} isWide onCross={() => close()} onClose={handleClose}>
      <iframe className="outside__page" title={name} srcDoc={page} ref={frame} onLoad={listen} />
    </WindowFrame>
  );
}
