import { ArrowUp, Folder } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { Disk } from '../disk/Disk.ts';
import { parentOf } from '../disk/paths.ts';
import { useDemoTexts } from '../useDemoTexts.ts';
import { FolderRows } from './FolderRows.tsx';
import type { OpenedWindow } from './Outside.ts';
import { useOutsideDialog } from './useOutsideDialog.ts';
import { WindowFrame } from './WindowFrame.tsx';

type FolderWindowProps = Extract<OpenedWindow, { kind: 'folder' }> & { disk: Disk };

/** Shows the drives of the made-up PC. The visitor can go through them, and choose a folder if the program asks for one. */
export function FolderWindow({ folder, chosen, isChoosing, copyFolder, leave, disk }: FolderWindowProps) {
  const { text } = useDemoTexts();
  const { dialog, close, handleClose } = useOutsideDialog(leave);
  const [path, setPath] = useState(folder);
  const files = useRef<HTMLDivElement>(null);
  const place = path || text('demo.computer');

  /* The pressed row goes away with its folder, and the keyboard must not lose its place. */
  useEffect(() => files.current?.focus(), [path]);

  return (
    <WindowFrame
      dialog={dialog}
      icon={Folder}
      title={text(isChoosing ? 'demo.choose' : 'demo.explorer')}
      onCross={() => close()}
      onClose={handleClose}
    >
      <div className="outside__place">
        <button
          className="icon-button"
          type="button"
          title={text('demo.up')}
          aria-label={text('demo.up')}
          disabled={path === ''}
          onClick={() => setPath(parentOf(path))}
        >
          <ArrowUp aria-hidden="true" />
        </button>
        <span className={path && 'outside__path'}>{place}</span>
      </div>
      <div key={path} className="outside__files" ref={files} role="group" tabIndex={-1} aria-label={place}>
        <FolderRows entries={disk.list(path)} chosen={path === folder ? chosen : undefined} onOpen={setPath} />
      </div>
      <p className="outside__note">{copyFolder ? text('demo.copyPlace', { folder: copyFolder }) : text('demo.madeUp')}</p>
      {isChoosing && (
        <div className="outside__buttons">
          <button className="button button--soft" type="button" onClick={() => close()}>
            {text('demo.cancel')}
          </button>
          <button className="button" type="button" disabled={path === ''} onClick={() => close(path)}>
            {text('demo.take')}
          </button>
        </div>
      )}
    </WindowFrame>
  );
}
