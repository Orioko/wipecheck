import type { RestoreReport } from '../../../../web/src/types.ts';
import { nameByTime, toLocalTime } from '../clock.ts';
import type { Copies } from '../copies.ts';
import type { Disk } from '../disk/Disk.ts';
import { baseName, join } from '../disk/paths.ts';
import { findItem } from '../madeUpItems.ts';
import type { NewPc } from '../newPc.ts';
import { PROGRAM_NAMES } from '../programs.ts';
import type { SavedCopy } from '../savedCopy.ts';
import type { Outside, OutsideWindow } from './Outside.ts';

type Answer = (args: any) => unknown;
type Page = 'installedPrograms' | 'gitDownload' | 'appInstaller';
type Name = Extract<OutsideWindow, { kind: 'program' }>['name'];

const PAGES: Record<Page, Name> = {
  installedPrograms: { key: 'demo.installedApps' },
  gitDownload: 'git-scm.com',
  appInstaller: 'Microsoft Store',
};
const LINUX_BYTES = 6.8 * 1024 ** 3;

interface Surroundings {
  outside: Outside;
  disk: Disk;
  copies: Copies;
  copy: SavedCopy;
  newPc: NewPc;
}

/** The commands that lead out of the program. */
export function createOutsideAnswers({ outside, disk, copies, copy, newPc }: Surroundings): Record<string, Answer> {
  const itemOf = (id: string) => findItem(id)!;
  const openFolder = (folder: string) => outside.show({ kind: 'folder', folder });
  const openProgram = (name: Name) => outside.show({ kind: 'program', name });

  /** Opens the folder of a file, as Windows does. */
  function showPlace(path: string): void {
    const folder = disk.folderOf(path);
    outside.show({ kind: 'folder', folder, chosen: folder === path ? undefined : baseName(path) });
  }

  async function moveInto(move: (folder: string) => RestoreReport): Promise<RestoreReport | null> {
    const folder = await outside.chooseFolder();
    return folder ? move(folder) : null;
  }

  return {
    pick_folder: () => outside.chooseFolder(),
    browse_copies: async () => {
      const folder = await outside.chooseFolder(copy.folder);
      return folder ? [copy.findIn(folder)] : null;
    },
    pick_drive_folder: ({ drive }: { drive: string }) => moveInto((folder) => newPc.moveDrive(drive, folder)),
    pick_item_folder: ({ id }: { id: string }) => moveInto((folder) => newPc.moveItem(id, folder)),
    show_item: ({ id }: { id: string }) => showPlace(itemOf(id).path),
    show_link: ({ link }: { link: string }) => showPlace(link),
    show_saved: ({ id }: { id: string }) => openFolder(copy.folderOf(itemOf(id))),
    show_restored: ({ id }: { id: string }) => showPlace(newPc.placeOf(itemOf(id))),
    open_backup: ({ folder }: { folder: string }) => openFolder(folder),
    open_copy_folder: () => openFolder(copy.folder),
    open_replaced: ({ folder }: { folder: string }) => openFolder(folder),
    open_guide: ({ folder }: { folder: string }) => outside.show({ kind: 'guide', folder, ...copies.guideOf(folder) }),
    open_program_list: () => outside.show({ kind: 'list', name: 'installed-programs.txt', lines: PROGRAM_NAMES }),
    open_browser: ({ id }: { id: string }) => {
      openProgram(String(itemOf(id).title.args?.text));
      return null;
    },
    open_page: ({ page }: { page: Page }) => openProgram(PAGES[page]),
    open_docker: () => openProgram('Docker Desktop'),
    find_recovery_key: () => openProgram({ key: 'demo.recoveryKeys' }),
    export_wsl: ({ destination }: { destination: string }) => {
      const archive = join(destination, `${nameByTime('wsl-Ubuntu-', toLocalTime(new Date()))}.tar`);
      disk.put(archive, LINUX_BYTES);
      return archive;
    },
  };
}
