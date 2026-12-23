import type { Wording } from './locales.ts';

const PLACEHOLDER = /\{(\w+)\}/;
const EVERY_PLACEHOLDER = new RegExp(PLACEHOLDER, 'g');

/** Takes the form that fits the count and puts the values into their places. */
export function createFiller(language: string) {
  const plurals = new Intl.PluralRules(language);

  function choose(wording: Wording, count: unknown): string {
    if (typeof wording === 'string') return wording;
    const form = typeof count === 'number' ? wording[plurals.select(count)] : undefined;
    return form ?? wording.other ?? '';
  }

  return {
    fill: (wording: Wording, count: unknown, show: (name: string) => string) =>
      choose(wording, count).replace(EVERY_PLACEHOLDER, (_, name: string) => show(name)),
    split: (wording: Wording) => choose(wording, undefined).split(PLACEHOLDER),
  };
}
