import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { DEFAULT_SETTINGS, isDefault } from '../../settings/settings.ts';
import { useSettings } from '../../settings/SettingsProvider.tsx';
import { Dialog } from '../ui/Dialog.tsx';
import { AppearanceSettings } from './AppearanceSettings.tsx';
import { CopySettings } from './CopySettings.tsx';
import { ScanSettings } from './ScanSettings.tsx';

export function SettingsDialog({ isOpen, onClose }: { isOpen: boolean; onClose: () => void }) {
  const { settings, saveError, change } = useSettings();
  const { t, say } = useTranslation();
  return (
    <Dialog title={t('settings.title')} isOpen={isOpen} onClose={onClose}>
      <AppearanceSettings />
      <ScanSettings isOpen={isOpen} />
      <CopySettings />
      {saveError && (
        <p className="notice notice--risk" role="alert">
          {t('settings.notSaved', { error: say(saveError) })}
        </p>
      )}
      <footer className="settings__footer">
        <span>{t('settings.version', { version: APP_VERSION })}</span>
        <button className="button button--link" type="button" disabled={isDefault(settings)} onClick={() => change(DEFAULT_SETTINGS)}>
          {t('settings.reset')}
        </button>
      </footer>
    </Dialog>
  );
}
