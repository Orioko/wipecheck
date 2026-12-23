import type { MessageKey } from '../../../web/src/i18n/locales.ts';
import type { Comparison, ScanProgress, ScanReport } from '../../../web/src/types.ts';
import { SYSTEM_DRIVE } from './madeUpDrives.ts';
import { ITEMS } from './madeUpItems.ts';
import { passSteps } from './work.ts';

const CHECKS: MessageKey[] = [
  'checkDrives',
  'checkFolders',
  'checkKeyFiles',
  'checkEncryption',
  'checkSshKeys',
  'checkObsidian',
  'checkGameSaves',
  'checkVirtualDisks',
  'checkModels',
  'checkSteam',
  'checkMozilla',
  'checkEarlierCopies',
  'checkBrowsers',
  'checkSavesInPrograms',
  'checkPrograms',
  'checkAppSettings',
  'checkWindowsSettings',
  'checkEnvFiles',
  'checkRepos',
  'checkOtherAccounts',
  'checkLooseFiles',
  'checkHiddenFolders',
  'checkClouds',
  'checkOtherFolders',
  'checkPersonalFolders',
  'checkUnknownApps',
  'checkLastCopy',
];

export async function scan(
  comparison: Comparison | null,
  tell: (progress: ScanProgress) => void,
): Promise<ScanReport | null> {
  const isFinished = await passSteps(
    CHECKS.map((key) => ({ key })),
    tell,
  );
  if (!isFinished) return null;
  return {
    createdAt: new Date().toISOString(),
    durationMs: 4200,
    systemDrive: SYSTEM_DRIVE,
    besideWindows: [],
    unknownDisks: [],
    windowsBytes: null,
    items: ITEMS,
    problems: [],
    skipped: [],
    comparison,
  };
}
