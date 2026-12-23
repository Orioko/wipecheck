import { useSyncExternalStore } from 'react';
import type { Disk } from '../disk/Disk.ts';
import { FolderWindow } from './FolderWindow.tsx';
import { GuideWindow } from './GuideWindow.tsx';
import { ListWindow } from './ListWindow.tsx';
import type { OpenedWindow, Outside } from './Outside.ts';
import { ProgramWindow } from './ProgramWindow.tsx';

/** Draws what lies on top of the program. */
export function OutsideWindows({ outside, disk }: { outside: Outside; disk: Disk }) {
  const windows = useSyncExternalStore(outside.subscribe, outside.getWindows);

  function draw(opened: OpenedWindow) {
    switch (opened.kind) {
      case 'folder':
        return <FolderWindow key={opened.id} {...opened} disk={disk} />;
      case 'guide':
        return <GuideWindow key={opened.id} {...opened} onFolder={(folder) => outside.show({ kind: 'folder', folder })} />;
      case 'list':
        return <ListWindow key={opened.id} {...opened} />;
      case 'program':
        return <ProgramWindow key={opened.id} {...opened} />;
    }
  }

  return windows.map(draw);
}
