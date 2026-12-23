import { ArrowLeft, Eye, EyeOff } from 'lucide-react';
import type { Restore } from '../../hooks/useRestore.ts';
import type { Session } from '../../hooks/useSession.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { SettingsButton } from '../settings/SettingsButton.tsx';
import { IconButton } from '../ui/IconButton.tsx';

interface RestoreHeaderProps {
  session: Session;
  restore: Restore;
  onLeave: () => void;
}

export function RestoreHeader({ session, restore, onLeave }: RestoreHeaderProps) {
  const { t } = useTranslation();
  const { areNamesHidden, setAreNamesHidden } = session;
  return (
    <header className="header header--short">
      <span className="header__brand">
        <IconButton icon={ArrowLeft} label={t('restore.back')} isDisabled={restore.isBusy} onClick={onLeave} />
        <img src={`${import.meta.env.BASE_URL}icon.svg`} alt="" width="24" height="24" />
        Wipecheck
      </span>
      <div className="header__actions">
        <IconButton
          icon={areNamesHidden ? EyeOff : Eye}
          label={t('toolbar.hideNames')}
          isPressed={areNamesHidden}
          onClick={() => setAreNamesHidden(!areNamesHidden)}
        />
        <SettingsButton />
      </div>
    </header>
  );
}
