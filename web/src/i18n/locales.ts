import de from '../../../locales/de.json' with { type: 'json' };
import en from '../../../locales/en.json' with { type: 'json' };
import es from '../../../locales/es.json' with { type: 'json' };
import fr from '../../../locales/fr.json' with { type: 'json' };
import ja from '../../../locales/ja.json' with { type: 'json' };
import ptBR from '../../../locales/pt-BR.json' with { type: 'json' };
import ru from '../../../locales/ru.json' with { type: 'json' };
import zhCN from '../../../locales/zh-CN.json' with { type: 'json' };

export type PluralForms = Partial<Record<Intl.LDMLPluralRule, string>>;
export type Wording = string | PluralForms;
export type InterfaceKey = keyof typeof en.interface;
export type MessageKey = keyof typeof en.messages;

export interface Locale {
  name: string;
  units: string[];
  separator: string;
  interface: Record<InterfaceKey, Wording>;
  messages: Record<MessageKey, Wording>;
}

export const LOCALES = {
  en,
  'zh-CN': zhCN,
  es,
  'pt-BR': ptBR,
  de,
  fr,
  ja,
  ru,
} satisfies Record<string, Locale>;

export type Language = keyof typeof LOCALES;

export const LANGUAGES = Object.keys(LOCALES) as Language[];
