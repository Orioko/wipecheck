import type { ThemeChoice } from '../../../web/src/settings/settings.ts';

const DARK = '(prefers-color-scheme: dark)';
const CONDITIONS: Record<ThemeChoice, string> = { system: DARK, dark: 'all', light: 'not all' };

const isDark = (rule: CSSRule): rule is CSSMediaRule => rule instanceof CSSMediaRule && rule.conditionText === DARK;

/** A window of Windows has a theme of its own. A page only has rules for a dark system, so their condition changes. */
export function createThemeSwitch(): (theme: ThemeChoice) => void {
  const rules = [...document.styleSheets].flatMap((sheet) => [...sheet.cssRules]).filter(isDark);
  return (theme) => {
    for (const { media } of rules) media.mediaText = CONDITIONS[theme];
    document.documentElement.style.colorScheme = theme === 'system' ? '' : theme;
  };
}
