import type { MessageKey } from '../i18n/locales.ts';
import type { Category } from '../types.ts';

/** Which steps of the scan belong to which category. */
export const CHECKS: Record<Category, MessageKey[]> = {
  secrets: ['checkSshKeys', 'checkGpgKeys', 'checkEnvFiles', 'checkKeyFiles'],
  code: ['checkRepos', 'checkHomeRepo'],
  files: ['checkPersonalFolders', 'checkOtherFolders', 'checkLooseFiles', 'checkHiddenFolders'],
  browsers: ['checkBrowsers', 'checkMozilla'],
  games: ['checkGameSaves', 'checkUnitySaves'],
  notes: ['checkObsidian'],
  settings: ['checkAppSettings'],
  virtual: ['checkVirtualDisks'],
  models: ['checkModels'],
  apps: ['checkPrograms'],
};
