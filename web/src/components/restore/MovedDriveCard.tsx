import { HardDriveDownload } from 'lucide-react';
import { useAction } from '../../hooks/useAction.ts';
import type { Restore } from '../../hooks/useRestore.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { MovedDrive } from '../../types.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { FilePath } from '../ui/FilePath.tsx';
import { NoteCard } from './NoteCard.tsx';

interface MovedDriveCardProps {
  moved: MovedDrive;
  restore: Restore;
  areNamesHidden: boolean;
}

export function MovedDriveCard({ moved, restore, areNamesHidden }: MovedDriveCardProps) {
  const { t } = useTranslation();
  const { drive, folder } = moved;
  const choosing = useAction(() => restore.moveDrive(drive));
  return (
    <NoteCard
      icon={HardDriveDownload}
      tone="caution"
      title={t('restore.driveTitle', { drive })}
      note={t('restore.driveNote')}
      action={
        <button className="button button--soft" type="button" disabled={restore.isBusy} onClick={() => choosing.run()}>
          {t('backup.change')}
        </button>
      }
    >
      <FilePath path={folder} isHidden={areNamesHidden} />
      <ErrorNote error={choosing.error} isHidden={areNamesHidden} />
    </NoteCard>
  );
}
