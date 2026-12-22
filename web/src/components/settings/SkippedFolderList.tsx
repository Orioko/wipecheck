import { X } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { pickFolder } from '../../lib/backend.ts';
import { foldersOnly, withFolder, withoutFolder } from '../../settings/skippedFolders.ts';
import type { DriveChoice } from '../../types.ts';
import { FilePath } from '../ui/FilePath.tsx';
import { IconButton } from '../ui/IconButton.tsx';

interface SkippedFolderListProps {
  drives: DriveChoice[];
  skipped: string[];
  onChange: (skipped: string[]) => void;
}

export function SkippedFolderList({ drives, skipped, onChange }: SkippedFolderListProps) {
  const { t } = useTranslation();
  const folders = foldersOnly(skipped, drives);

  async function handleAdd(): Promise<void> {
    const folder = await pickFolder();
    if (folder) onChange(withFolder(skipped, folder, drives));
  }

  return (
    <>
      <div className="row">
        <span className="row__text">
          <span>{t('settings.skipped')}</span>
          {folders.length === 0 && <span className="row__note">{t('settings.noSkipped')}</span>}
        </span>
        <button className="button button--soft" type="button" onClick={() => void handleAdd()}>
          {t('settings.addFolder')}
        </button>
      </div>
      {folders.map((folder) => (
        <div key={folder} className="row row--nested">
          <FilePath path={folder} isHidden={false} />
          <IconButton icon={X} label={`${t('settings.remove')} ${folder}`} onClick={() => onChange(withoutFolder(skipped, folder))} />
        </div>
      ))}
    </>
  );
}
