import type { Language, Wording } from '../../../web/src/i18n/locales.ts';
import { createFiller } from '../../../web/src/i18n/wording.ts';
import de from '../../locales/de.json' with { type: 'json' };
import en from '../../locales/en.json' with { type: 'json' };
import es from '../../locales/es.json' with { type: 'json' };
import fr from '../../locales/fr.json' with { type: 'json' };
import ja from '../../locales/ja.json' with { type: 'json' };
import ptBR from '../../locales/pt-BR.json' with { type: 'json' };
import ru from '../../locales/ru.json' with { type: 'json' };
import zhCN from '../../locales/zh-CN.json' with { type: 'json' };

export type TextKey = keyof typeof en;
export type Texts = (key: TextKey, values?: Record<string, string | number>) => string;

/** What the page around the program says. The program brings its own texts. */
export const PAGE_TEXTS: Record<Language, Record<TextKey, Wording>> = {
  en,
  'zh-CN': zhCN,
  es,
  'pt-BR': ptBR,
  de,
  fr,
  ja,
  ru,
};

export function createTexts(language: Language): Texts {
  const { fill } = createFiller(language);
  return (key, values = {}) => fill(PAGE_TEXTS[language][key], values.count, (name) => String(values[name] ?? ''));
}
