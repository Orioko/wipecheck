import type { Act } from '../../demo/src/answers.ts';
import type { Language } from '../../../web/src/i18n/locales.ts';

export const SOURCE = 'https://github.com/Orioko/wipecheck';
export const DOWNLOAD = `${SOURCE}/releases/latest`;
export const PROBLEMS = `${SOURCE}/issues`;
export const LICENCE = `${SOURCE}/blob/main/LICENSE`;

const HOST = 'https://orioko.github.io';

/** English lives at the top, every other language in a folder of its own. */
export const folderOf = (language: Language) => (language === 'en' ? '' : `${language}/`);

export function createAddresses(base: string) {
  return {
    page: (language: Language) => `${base}${folderOf(language)}`,
    fullPage: (language: Language) => `${HOST}${base}${folderOf(language)}`,
    preview: `${HOST}${base}preview.png`,
    demo: (language: Language, act: Act) => `${base}demo/?lang=${language}&act=${act}`,
  };
}

export type Addresses = ReturnType<typeof createAddresses>;
