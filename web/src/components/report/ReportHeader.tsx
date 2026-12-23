import { Eye, EyeOff, RefreshCw } from 'lucide-react';
import type { Session } from '../../hooks/useSession.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { Scenario } from '../../lib/places.ts';
import { SearchButton, type SearchScope } from '../search/SearchButton.tsx';
import { SettingsButton } from '../settings/SettingsButton.tsx';
import { IconButton } from '../ui/IconButton.tsx';
import { Switch } from '../ui/Switch.tsx';

interface ReportHeaderProps {
  session: Session;
  search: SearchScope;
  isBusy: boolean;
  onRescan: () => void;
}

export function ReportHeader({ session, search, isBusy, onRescan }: ReportHeaderProps) {
  const { scenario, setScenario, areNamesHidden, setAreNamesHidden } = session;
  const { t } = useTranslation();
  const scenarios: { id: Scenario; label: string }[] = [
    { id: 'reinstall', label: t('plan.reinstall') },
    { id: 'newPc', label: t('plan.newPc') },
  ];
  return (
    <header className="header">
      <span className="header__brand">
        <img src={`${import.meta.env.BASE_URL}icon.svg`} alt="" width="24" height="24" />
        Wipecheck
      </span>
      <Switch
        name="scenario"
        legend={t('toolbar.plan')}
        options={scenarios}
        value={scenario}
        isDisabled={isBusy}
        onChange={setScenario}
      />
      <div className="header__actions">
        <SearchButton scope={search} />
        <IconButton
          icon={areNamesHidden ? EyeOff : Eye}
          label={t('toolbar.hideNames')}
          isPressed={areNamesHidden}
          onClick={() => setAreNamesHidden(!areNamesHidden)}
        />
        <IconButton
          icon={RefreshCw}
          className="icon-button--turning"
          label={t('toolbar.rescan')}
          isDisabled={isBusy}
          onClick={onRescan}
        />
        <SettingsButton />
      </div>
    </header>
  );
}
