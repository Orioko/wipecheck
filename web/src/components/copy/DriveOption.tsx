import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { iconOfDrive } from '../../lib/icons.ts';
import type { DriveChoice } from '../../types.ts';
import { IconTile } from '../ui/IconTile.tsx';

interface DriveOptionProps {
  drive: DriveChoice;
  isSuggested: boolean;
  /** What speaks against this drive, if it can still be chosen. */
  caution: string | null;
  /** Why this drive does not suit. */
  obstacle: string | null;
  onChoose: () => void;
}

export function DriveOption({ drive, isSuggested, caution, obstacle, onChoose }: DriveOptionProps) {
  const { t, formatBytes } = useTranslation();
  const { root, label, kind, freeBytes, totalBytes } = drive;
  const usedShare = totalBytes > 0 ? 1 - freeBytes / totalBytes : 0;
  return (
    <button className="card drive" type="button" disabled={obstacle !== null} onClick={onChoose}>
      <IconTile icon={iconOfDrive(drive)} tone={obstacle ? 'quiet' : 'accent'} />
      <span className="drive__text">
        <span className="drive__name">
          {label || t(`driveKind.${kind}`)} ({root.slice(0, 2)})
          {isSuggested && <span className="drive__tag">{t('drive.recommended')}</span>}
        </span>
        <span className="drive__bar">
          <span style={{ width: `${usedShare * 100}%` }} />
        </span>
        <span className="drive__note">
          {obstacle ?? t('drive.free', { free: formatBytes(freeBytes), total: formatBytes(totalBytes) })}
        </span>
        {caution && !obstacle && <span className="drive__caution">{caution}</span>}
      </span>
    </button>
  );
}
