import { Settings } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { IconButton } from '../ui/IconButton.tsx';
import { SettingsDialog } from './SettingsDialog.tsx';

export function SettingsButton() {
  const [isOpen, setIsOpen] = useState(false);
  const { t } = useTranslation();
  return (
    <>
      <IconButton
        icon={Settings}
        className={`icon-button--gear ${isOpen ? 'icon-button--open' : ''}`}
        label={t('toolbar.settings')}
        onClick={() => setIsOpen(true)}
      />
      <SettingsDialog isOpen={isOpen} onClose={() => setIsOpen(false)} />
    </>
  );
}
