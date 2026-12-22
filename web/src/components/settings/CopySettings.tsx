import { X } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { pickFolder } from '../../lib/backend.ts';
import { useSettings } from '../../settings/SettingsProvider.tsx';
import { FilePath } from '../ui/FilePath.tsx';
import { IconButton } from '../ui/IconButton.tsx';
import { SettingsGroup } from './SettingsGroup.tsx';

export function CopySettings() {
  const { settings, change } = useSettings();
  const { t } = useTranslation();

  async function handleBrowse(): Promise<void> {
    const destination = await pickFolder();
    if (destination) change({ destination });
  }

  return (
    <SettingsGroup title={t('settings.copies')}>
      <div className="row">
        <span className="row__text">
          <span>{t('settings.destination')}</span>
          {settings.destination === null && <span className="row__note">{t('settings.automatic')}</span>}
        </span>
        <button className="button button--soft" type="button" onClick={() => void handleBrowse()}>
          {t('settings.browse')}
        </button>
      </div>
      {settings.destination !== null && (
        <div className="row row--nested">
          <FilePath path={settings.destination} isHidden={false} />
          <IconButton icon={X} label={t('settings.useAutomatic')} onClick={() => change({ destination: null })} />
        </div>
      )}
    </SettingsGroup>
  );
}
