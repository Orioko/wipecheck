import { join, parentOf, split } from './paths.ts';

/** A number is the size of a file. */
export interface Folder {
  [name: string]: Folder | number;
}

export interface Entry {
  name: string;
  path: string;
  /** Nothing for a folder. */
  bytes: number | null;
}

const isFolder = (found: Folder | number | undefined): found is Folder => typeof found === 'object';

const isAfter = (left: Entry, right: Entry) =>
  Number(left.bytes !== null) - Number(right.bytes !== null) || left.name.localeCompare(right.name, 'en');

/** All drives of a PC that does not exist. */
export class Disk {
  private readonly drives: Folder = {};

  /** Adds to what is there already. */
  put(path: string, content: Folder | number): void {
    const names = split(path);
    const name = names.pop()!;
    let around = this.drives;
    for (const step of names) around = this.enter(around, step);
    if (!isFolder(content)) {
      around[name] = content;
      return;
    }
    this.enter(around, name);
    for (const [inner, value] of Object.entries(content)) this.put(join(path, inner), value);
  }

  /** What is in a folder: first the folders, then the files. */
  list(path: string): Entry[] {
    const found = this.find(path);
    if (!isFolder(found)) return [];
    return Object.entries(found)
      .map(([name, content]) => ({ name, path: join(path, name), bytes: isFolder(content) ? null : content }))
      .sort(isAfter);
  }

  has = (path: string): boolean => this.find(path) !== undefined;

  /** The folder itself, or the folder around a file. */
  folderOf = (path: string): string => (isFolder(this.find(path)) ? path : parentOf(path));

  private find(path: string): Folder | number | undefined {
    return split(path).reduce<Folder | number | undefined>(
      (found, name) => (isFolder(found) ? found[name] : undefined),
      this.drives,
    );
  }

  private enter(folder: Folder, name: string): Folder {
    const found = folder[name];
    return isFolder(found) ? found : (folder[name] = {});
  }
}
