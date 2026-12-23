/** The names on the way to a folder, from the drive on. */
export const split = (path: string): string[] => path.split('\\').filter(Boolean);

/** Only a drive ends with a backslash. Nothing stands for the list of all drives. */
const toPath = (names: string[]): string => (names.length === 1 ? `${names[0]}\\` : names.join('\\'));

export const join = (folder: string, name: string): string => toPath([...split(folder), ...split(name)]);

export const parentOf = (path: string): string => toPath(split(path).slice(0, -1));

export const baseName = (path: string): string => split(path).at(-1) ?? '';

export const driveOf = (path: string): string => split(path)[0] ?? '';

export const isInside = (path: string, folder: string): boolean =>
  `${split(path).join('\\')}\\`.toLowerCase().startsWith(`${split(folder).join('\\')}\\`.toLowerCase());
