import type { Destination } from '../../hooks/useDestination.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { leavesWithUser } from '../../lib/destination.ts';
import type { Scenario } from '../../lib/places.ts';
import type { Message, ReportItem } from '../../types.ts';

interface CopyAdviceProps {
  pending: ReportItem[];
  openApps: Message[];
  scenario: Scenario;
  destination: Destination;
}

/** What to know before the copy starts. */
export function CopyAdvice({ pending, openApps, scenario, destination }: CopyAdviceProps) {
  const { t, say, formatList } = useTranslation();
  const { folder, drive, isUnsafe, isLoading } = destination;
  const names = [...new Set(openApps.map((app) => say(app)))];
  const staysInPc = scenario === 'newPc' && drive !== undefined && !leavesWithUser(drive);
  const isBeside = scenario === 'reinstall' && !isUnsafe && drive !== undefined && drive.isBesideWindows !== false;
  return (
    <>
      {isUnsafe && <p className="dock__warning">{t(`advice.${scenario}`, { drive: folder.slice(0, 2) })}</p>}
      {isBeside && (
        <p className="dock__caution">
          {t(drive.isBesideWindows ? 'advice.besideWindows' : 'advice.unknownDisk', { drive: folder.slice(0, 2) })}
        </p>
      )}
      {folder === '' && <p>{t(isLoading ? 'backup.searching' : 'backup.noDrive')}</p>}
      {names.length > 0 && <p className="dock__caution">{t('advice.closeFirst', { names: formatList(names) })}</p>}
      {staysInPc && !isUnsafe && <p>{t('advice.takeDrive')}</p>}
      {pending.some((item) => item.sensitive) && <p>{t('advice.notEncrypted')}</p>}
    </>
  );
}
