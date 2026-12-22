import type { DriveChoice, SkippedLink } from '../types.ts';
import type { Copy, CopyFolder } from './copy.ts';
import { driveOf, leavesWithUser } from './destination.ts';
import type { Scenario } from './places.ts';
import { plain, type Task } from './tasks.ts';

/** A copy on a disk inside the old PC gets to the new one only if the user moves it. */
function listDrivesToTake(folders: CopyFolder[], drives: DriveChoice[]): Task[] {
  const stuck = new Map<string, string[]>();
  for (const { path, destination } of folders) {
    const drive = driveOf(destination, drives);
    if (!drive || leavesWithUser(drive)) continue;
    const letter = drive.root.slice(0, 2);
    stuck.set(letter, [...(stuck.get(letter) ?? []), path]);
  }
  return [...stuck].map(([letter, paths]) => ({
    /* Another folder on a drive that was taken already means that it is back in the PC. */
    id: ['take', letter, ...paths].join(' '),
    kind: 'take',
    items: [],
    name: plain(letter),
    folders: paths,
  }));
}

function listLinks(links: SkippedLink[]): Task[] {
  if (links.length === 0) return [];
  const id = ['links', ...links.map(({ path }) => path).sort()].join(' ');
  return [{ id, kind: 'links', items: [], name: null, links }];
}

/** Work that appears only after something was copied. */
export function listCopyTasks({ folders, links }: Copy, drives: DriveChoice[], scenario: Scenario): Task[] {
  return [...(scenario === 'newPc' ? listDrivesToTake(folders, drives) : []), ...listLinks(links)];
}
