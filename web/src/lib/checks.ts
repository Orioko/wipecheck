import type { MessageKey } from '../i18n/locales.ts';
import type { Category } from '../types.ts';

/** Which steps of the scan belong to which category. */
export const CHECKS: Record<Category, MessageKey[]> = {
  secrets: ['checkSshKeys', 'checkGpgKeys', 'checkEnvFiles', 'checkKeyFiles', 'checkEncryption'],
  code: ['checkRepos', 'checkHomeRepo'],
  files: [
    'checkPersonalFolders',
    'checkOtherFolders',
    'checkOtherAccounts',
    'checkEarlierCopies',
    'checkLooseFiles',
    'checkHiddenFolders',
    'checkLastCopy',
  ],
  browsers: ['checkBrowsers', 'checkMozilla'],
  games: ['checkGameSaves', 'checkUnitySaves'],
  notes: ['checkObsidian'],
  settings: ['checkAppSettings', 'checkWindowsSettings'],
  virtual: ['checkVirtualDisks'],
  models: ['checkModels'],
  apps: ['checkPrograms'],
};
