import type { Message, MessageValue } from '../types.ts';
import { maskText } from '../lib/maskText.ts';
import { LOCALES, type InterfaceKey, type Language, type Locale, type Wording } from './locales.ts';

export type Values = Record<string, string | number>;

export interface Translator {
  language: Language;
  /** The text of the interface. */
  t: (key: InterfaceKey, values?: Values) => string;
  /** The same text cut at its placeholders: every second part is the name of a value. */
  split: (key: InterfaceKey) => string[];
  /** A message from the scanner. Hides names and paths on request, but not the wording around them. */
  say: (message: Message, areNamesHidden?: boolean) => string;
  formatBytes: (bytes: number) => string;
  formatDate: (date: Date) => string;
  /** Without the time of the day. */
  formatDay: (date: Date) => string;
  formatList: (parts: string[]) => string;
}

const PLACEHOLDER = /\{(\w+)\}/;
const EVERY_PLACEHOLDER = new RegExp(PLACEHOLDER, 'g');
const PUBLIC_ARGUMENTS = new Set(['app', 'cloud']);

export function createTranslator(language: Language): Translator {
  const locale: Locale = LOCALES[language];
  const plurals = new Intl.PluralRules(language);
  const numbers = new Intl.NumberFormat(language);
  const lists = new Intl.ListFormat(language, { type: 'conjunction' });
  const days = new Intl.DateTimeFormat(language, { dateStyle: 'medium' });
  const dates = new Intl.DateTimeFormat(language, { dateStyle: 'long', timeStyle: 'short' });

  function choose(wording: Wording, count: unknown): string {
    if (typeof wording === 'string') return wording;
    const form = typeof count === 'number' ? wording[plurals.select(count)] : undefined;
    return form ?? wording.other ?? '';
  }

  function fill(wording: Wording, count: unknown, show: (name: string) => string): string {
    return choose(wording, count).replace(EVERY_PLACEHOLDER, (_, name: string) => show(name));
  }

  function showValue(value: MessageValue | undefined, isHidden: boolean, areNamesHidden: boolean): string {
    if (value === undefined) return '';
    if (typeof value === 'number') return numbers.format(value);
    if (typeof value === 'string') return isHidden ? maskText(value) : value;
    if (Array.isArray(value)) return value.map((part) => say(part, areNamesHidden)).join(locale.separator);
    return say(value, areNamesHidden);
  }

  function say({ key, args = {} }: Message, areNamesHidden = false): string {
    const show = (name: string) => showValue(args[name], areNamesHidden && !PUBLIC_ARGUMENTS.has(name), areNamesHidden);
    return fill(locale.messages[key] ?? key, args.count, show);
  }

  function formatBytes(bytes: number): string {
    let value = bytes;
    let unit = 0;
    while (value >= 1000 && unit < locale.units.length - 1) {
      value /= 1024;
      unit += 1;
    }
    const digits = unit === 0 || value >= 10 ? 0 : 1;
    const shown = value.toLocaleString(language, { minimumFractionDigits: digits, maximumFractionDigits: digits });
    return `${shown} ${locale.units[unit]}`;
  }

  return {
    language,
    t: (key, values = {}) => fill(locale.interface[key], values.count, (name) => showValue(values[name], false, false)),
    split: (key) => choose(locale.interface[key], undefined).split(PLACEHOLDER),
    say,
    formatBytes,
    formatDate: (date) => dates.format(date),
    formatDay: (date) => days.format(date),
    formatList: (parts) => lists.format(parts),
  };
}
