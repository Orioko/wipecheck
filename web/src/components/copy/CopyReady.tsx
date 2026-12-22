import { FolderOutput } from 'lucide-react';
import type { Destination } from '../../hooks/useDestination.ts';
import type { CopyPassword } from '../../hooks/usePassword.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { CopyFolder } from '../../lib/copy.ts';
import { letterOf } from '../../lib/destination.ts';
import { iconOfDrive } from '../../lib/icons.ts';
import type { Scenario } from '../../lib/places.ts';
import { totalBytes } from '../../lib/totalBytes.ts';
import type { Message, ReportItem } from '../../types.ts';
import { PasswordAdvice } from '../password/PasswordAdvice.tsx';
import { FilePath } from '../ui/FilePath.tsx';
import { IconTile } from '../ui/IconTile.tsx';
import { CopyAdvice } from './CopyAdvice.tsx';

interface CopyReadyProps {
  pending: ReportItem[];
  openApps: Message[];
  scenario: Scenario;
  destination: Destination;
  password: CopyPassword;
  /** What was copied before. */
  folders: CopyFolder[];
  areNamesHidden: boolean;
  /** A copy exists already, and this one adds to it. */
  isRepeated: boolean;
  isBusy: boolean;
  onStart: () => void;
}

export function CopyReady(props: CopyReadyProps) {
  const { pending, openApps, scenario, destination, areNamesHidden, isRepeated, isBusy, onStart } = props;
  const { password, folders } = props;
  const { t, formatBytes } = useTranslation();
  const { folder, drive, isUnsafe, setIsChoosing } = destination;
  const isEmpty = pending.length === 0;
  const needsDrive = folder === '' || isUnsafe;
  const letter = letterOf(folder);
  const values = { items: t('backup.items', { count: pending.length }), size: formatBytes(totalBytes(pending)) };

  function nameButton(): string {
    if (isRepeated) return t('backup.saveLeft');
    return letter ? t('backup.saveTo', { drive: letter }) : t('backup.save');
  }

  return (
    <div className="dock__row">
      <IconTile icon={drive ? iconOfDrive(drive) : FolderOutput} tone={isUnsafe ? 'risk' : 'accent'} />
      <div className="dock__text">
        <p className="dock__title">{isEmpty ? t('backup.nothing') : t(isRepeated ? 'backup.left' : 'backup.ready', values)}</p>
        {!needsDrive && (
          <p className="dock__folder">
            <FilePath path={folder} isHidden={areNamesHidden} />
            <button className="button button--link" type="button" disabled={isBusy} onClick={() => setIsChoosing(true)}>
              {t('backup.change')}
            </button>
          </p>
        )}
        <CopyAdvice openApps={openApps} scenario={scenario} destination={destination} />
        {!isEmpty && (
          <PasswordAdvice pending={pending} password={password} folders={folders} isBusy={isBusy} />
        )}
      </div>
      {needsDrive ? (
        <button className="button" type="button" disabled={isBusy} onClick={() => setIsChoosing(true)}>
          {t('backup.chooseDrive')}
        </button>
      ) : (
        <button className="button" type="button" disabled={isEmpty || isBusy} onClick={onStart}>
          {nameButton()}
        </button>
      )}
    </div>
  );
}
