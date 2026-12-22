import { FolderOpen } from 'lucide-react';
import { useAction } from '../../hooks/useAction.ts';
import type { Destination } from '../../hooks/useDestination.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { pickFolder } from '../../lib/backend.ts';
import { folderOn, sortDrives } from '../../lib/destination.ts';
import type { Scenario } from '../../lib/places.ts';
import type { DriveChoice } from '../../types.ts';
import { Dialog } from '../ui/Dialog.tsx';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { DriveOption } from './DriveOption.tsx';

interface DestinationDialogProps {
  destination: Destination;
  scenario: Scenario;
  neededBytes: number;
  onChoose: (folder: string) => void;
}

export function DestinationDialog({ destination, scenario, neededBytes, onChoose }: DestinationDialogProps) {
  const { t, formatBytes } = useTranslation();
  const { drives, suggested, isLoading, isChoosing, setIsChoosing } = destination;
  const browsing = useAction(async () => {
    const folder = await pickFolder();
    if (folder) onChoose(folder);
  });

  function findObstacle(drive: DriveChoice): string | null {
    if (drive.isSystem) return t(`drive.${scenario}System`);
    return drive.freeBytes < neededBytes ? t('drive.small', { size: formatBytes(neededBytes) }) : null;
  }

  function findCaution({ isBesideWindows, root }: DriveChoice): string | null {
    if (scenario !== 'reinstall' || isBesideWindows === false) return null;
    return t(isBesideWindows ? 'drive.besideWindows' : 'advice.unknownDisk', { drive: root.slice(0, 2) });
  }

  return (
    <Dialog title={t('drive.title')} isOpen={isChoosing} onClose={() => setIsChoosing(false)}>
      <p className="dialog__note">{t(`drive.${scenario}`)}</p>
      {isLoading && <p className="dialog__note">{t('backup.searching')}</p>}
      <div className="drives">
        {sortDrives(drives, suggested, neededBytes).map((drive) => (
          <DriveOption
            key={drive.root}
            drive={drive}
            isSuggested={drive.root === suggested?.root}
            caution={findCaution(drive)}
            obstacle={findObstacle(drive)}
            onChoose={() => onChoose(folderOn(drive))}
          />
        ))}
      </div>
      <button className="button button--soft" type="button" onClick={browsing.run}>
        <FolderOpen aria-hidden="true" />
        {t('drive.other')}
      </button>
      <ErrorNote error={browsing.error} />
    </Dialog>
  );
}
