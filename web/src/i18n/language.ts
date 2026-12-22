import { LANGUAGES, type Language } from './locales.ts';

const primary = (language: string) => language.split('-')[0]?.toLowerCase();

/** Without a choice of the user, takes the first language of Windows that has a translation. */
export function resolveLanguage(chosen: string | null, preferred: readonly string[]): Language {
  const exact = LANGUAGES.find((language) => language === chosen);
  if (exact) return exact;
  for (const wanted of preferred) {
    const match = LANGUAGES.find((language) => primary(language) === primary(wanted));
    if (match) return match;
  }
  return 'en';
}
