import { LANGUAGES, LOCALES, type InterfaceKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { ThemeChoice } from '../../settings/settings.ts';
import { useSettings } from '../../settings/SettingsProvider.tsx';
import { Switch } from '../ui/Switch.tsx';
import { SettingsGroup } from './SettingsGroup.tsx';

const THEMES: { id: ThemeChoice; label: InterfaceKey }[] = [
  { id: 'system', label: 'settings.asWindows' },
  { id: 'light', label: 'settings.light' },
  { id: 'dark', label: 'settings.dark' },
];

export function AppearanceSettings() {
  const { settings, change } = useSettings();
  const { t } = useTranslation();
  return (
    <SettingsGroup title={t('settings.appearance')}>
      <label className="row">
        <span className="row__text">{t('settings.language')}</span>
        <select value={settings.language ?? ''} onChange={(event) => change({ language: event.target.value || null })}>
          <option value="">{t('settings.asWindows')}</option>
          {LANGUAGES.map((language) => (
            <option key={language} value={language} lang={language}>
              {LOCALES[language].name}
            </option>
          ))}
        </select>
      </label>
      <div className="row">
        <span className="row__text" aria-hidden="true">
          {t('settings.theme')}
        </span>
        <Switch
          name="theme"
          legend={t('settings.theme')}
          options={THEMES.map(({ id, label }) => ({ id, label: t(label) }))}
          value={settings.theme}
          onChange={(theme) => change({ theme })}
        />
      </div>
    </SettingsGroup>
  );
}
