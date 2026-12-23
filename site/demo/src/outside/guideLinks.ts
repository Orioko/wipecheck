import { join } from '../disk/paths.ts';

/** The guide links to the folders next to it, such as `./secrets/2%20SSH%20keys/`. */
export const folderOfLink = (href: string, copyFolder: string): string =>
  join(copyFolder, href.replace(/^\.\//, '').split('/').map(decodeURIComponent).join('\\'));
