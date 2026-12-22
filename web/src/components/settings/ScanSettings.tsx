import { useDrives } from '../../hooks/useDrives.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { isSkipped, withFolder, withoutFolder } from '../../settings/skippedFolders.ts';
import { useSettings } from '../../settings/SettingsProvider.tsx';
import { Toggle } from '../ui/Toggle.tsx';
import { SettingsGroup } from './SettingsGroup.tsx';
import { SkippedFolderList } from './SkippedFolderList.tsx';

export function ScanSettings({ isOpen }: { isOpen: boolean }) {
  const { settings, change } = useSettings();
  const { t } = useTranslation();
  const drives = useDrives(() => isOpen).drives.filter((drive) => drive.kind === 'fixed');
  const skipped = settings.skippedFolders;
  const handleSkippedChange = (skippedFolders: string[]) => change({ skippedFolders });

  return (
    <>
      <SettingsGroup title={t('settings.drives')} note={t('settings.nextScan')}>
        {drives.map(({ root, label, isSystem }) => (
          <Toggle
            key={root}
            label={`${label || t('driveKind.fixed')} (${root.slice(0, 2)})`}
            note={isSystem ? t('settings.systemDrive') : undefined}
            isOn={isSystem || !isSkipped(skipped, root)}
            isDisabled={isSystem}
            onChange={(isOn) =>
              handleSkippedChange(isOn ? withoutFolder(skipped, root) : withFolder(skipped, root, drives))
            }
          />
        ))}
        <SkippedFolderList drives={drives} skipped={skipped} onChange={handleSkippedChange} />
      </SettingsGroup>
      <SettingsGroup title={t('settings.report')}>
        <Toggle label={t('settings.hideNames')} isOn={settings.hideNames} onChange={(hideNames) => change({ hideNames })} />
      </SettingsGroup>
    </>
  );
}
