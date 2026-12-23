import type { Message, MessageValue } from '../types.ts';
import { maskText } from '../lib/maskText.ts';
import { LOCALES, type InterfaceKey, type Language, type Locale } from './locales.ts';
import { createFiller } from './wording.ts';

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

const PUBLIC_ARGUMENTS = new Set(['app', 'cloud']);

export function createTranslator(language: Language): Translator {
  const locale: Locale = LOCALES[language];
  const { fill, split } = createFiller(language);
  const numbers = new Intl.NumberFormat(language);
  const lists = new Intl.ListFormat(language, { type: 'conjunction' });
  const days = new Intl.DateTimeFormat(language, { dateStyle: 'medium' });
  const dates = new Intl.DateTimeFormat(language, { dateStyle: 'long', timeStyle: 'short' });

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
    split: (key) => split(locale.interface[key]),
    say,
    formatBytes,
    formatDate: (date) => dates.format(date),
    /* A line must not break in the middle of a date. */
    formatDay: (date) => days.format(date).replaceAll(' ', '\u00a0'),
    formatList: (parts) => lists.format(parts),
  };
}
