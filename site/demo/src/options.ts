import type { ThemeChoice } from '../../../web/src/settings/settings.ts';
import type { Act } from './answers.ts';

const THEMES: ThemeChoice[] = ['system', 'light', 'dark'];

/** What the page around the demo wants to see. */
export function readOptions(search: string): { act: Act; language: string | null; theme: ThemeChoice } {
  const wanted = new URLSearchParams(search);
  return {
    act: wanted.get('act') === 'after' ? 'after' : 'before',
    language: wanted.get('lang'),
    theme: THEMES.find((theme) => theme === wanted.get('theme')) ?? 'system',
  };
}
