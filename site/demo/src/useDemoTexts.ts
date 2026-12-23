import { resolveLanguage } from '../../../web/src/i18n/language.ts';
import { useSettings } from '../../../web/src/settings/SettingsProvider.tsx';
import { createTexts } from '../../src/i18n/texts.ts';

/** The demo speaks the language that the visitor has set in the program. */
export function useDemoTexts() {
  const { settings } = useSettings();
  const language = resolveLanguage(settings.language, navigator.languages);
  return { language, text: createTexts(language) };
}
