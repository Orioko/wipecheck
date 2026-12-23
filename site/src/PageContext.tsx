import { createContext, useContext } from 'react';
import type { Language } from '../../web/src/i18n/locales.ts';
import { createTranslator, type Translator } from '../../web/src/i18n/translator.ts';
import { createTexts, type Texts } from './i18n/texts.ts';
import { createAddresses, type Addresses } from './lib/addresses.ts';

interface Page {
  language: Language;
  text: Texts;
  /** The words of the program itself. */
  program: Translator;
  addresses: Addresses;
}

export const createPage = (language: Language, base: string): Page => ({
  language,
  text: createTexts(language),
  program: createTranslator(language),
  addresses: createAddresses(base),
});

export const PageContext = createContext(createPage('en', '/'));

export const usePage = () => useContext(PageContext);
