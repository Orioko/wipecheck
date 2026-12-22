import { createContext, useContext, useLayoutEffect, useMemo, type ReactNode } from 'react';
import type { Language } from './locales.ts';
import { createTranslator, type Translator } from './translator.ts';

const TranslationContext = createContext<Translator>(createTranslator('en'));

export const useTranslation = () => useContext(TranslationContext);

export function TranslationProvider({ language, children }: { language: Language; children: ReactNode }) {
  const translator = useMemo(() => createTranslator(language), [language]);

  useLayoutEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  return <TranslationContext value={translator}>{children}</TranslationContext>;
}
